// Minimal RFC 959 subset on Bun.listen. Bun shares one socket handler across connections, so every
// connection carries a small state object and the handler dispatches on it.
import type { App } from "../types.ts";
import type { FileRow, FolderRow } from "../http/common.ts";
import { createFolder, folderByPath } from "../http/common.ts";
import { HttpError } from "../http/auth.ts";
import { ingestFile } from "../storage/ingest.ts";
import { constantTimeEqual, mimeFor, newHasher, normalisePath, now, safeName } from "../util.ts";
import { existsSync, mkdirSync, rmSync, statSync } from "node:fs";
import { join } from "node:path";

type CtrlState = {
  kind: "control";
  buf: string;
  user: string;
  authed: boolean;
  type: "I" | "A";
  cwd: string;
  rnfr: string | null;
  fails: number;
  pasv: { server: any; port: number } | null;
  dataP: Promise<DataSock> | null;
  pending: Pending | null;
};
type DataState = { kind: "data"; ctrl: CtrlState; size: number };
type DataSock = any;
type Pending = { mode: "stor" | "retr" | "list"; writer?: any; chunks?: string[]; hasher?: { update: (b: Uint8Array) => void }; onDone?: () => void };

export function startFtp(app: App) {
  if (!app.cfg.ftp.enabled) return null;
  const db = app.db;
  const usedPorts = new Set<number>();

  function dataListener(st: CtrlState): number {
    const cfg = app.cfg.ftp;
    const width = Math.max(1, cfg.pasv_max - cfg.pasv_min + 1);
    // The configured window is a preference, not a hard limit. Another FTP server, a
    // second KFiles on the same machine, or anything else can be sitting in it. When
    // that happens the transfer moves to the next window instead of failing with
    // "no passive port free", which a person reads as a broken feature rather than a
    // busy machine. The bind is the test: a port only counts as free if it actually
    // listens.
    const windows = 8;
    let lastErr: unknown = null;
    for (let w = 0; w < windows; w++) {
      const base = cfg.pasv_min + w * width;
      for (let port = base; port < base + width && port <= 65535; port++) {
        if (usedPorts.has(port)) continue;
        let resolveConn: (s: DataSock) => void = () => {};
        const connP = new Promise<DataSock>((r) => (resolveConn = r));
        try {
          const server = Bun.listen<any>({
            hostname: "0.0.0.0",
            port,
            socket: {
              open(sock) {
                (sock.data as any) = { kind: "data", ctrl: st, size: 0 } as DataState;
                resolveConn(sock);
              },
              async data(sock, chunk) {
                const ds = (sock.data as any) as DataState;
                ds.size += chunk.length;
                const pending = ds.ctrl.pending;
                if (pending?.mode === "stor" && pending.writer) {
                  // The bytes have to reach the hash as well as the file: an FTP upload
                  // used to be recorded with the sha256 of nothing, so the store held
                  // the file but called it e3b0c442... and dedupe could never hit.
                  pending.hasher?.update(chunk);
                  await pending.writer.write(chunk);
                }
              },
              close(sock) {
                const ds = (sock.data as any) as DataState | undefined;
                ds?.ctrl.pending?.onDone?.();
              },
              error(_sock, err) { console.warn("[kfiles] ftp data connection error", err); },
            },
          });
          usedPorts.add(port);
          if (w > 0) {
            console.warn(`[kfiles] passive FTP window ${cfg.pasv_min}-${cfg.pasv_max} was busy; using port ${port}`);
          }
          st.pasv = { server, port };
          st.dataP = connP;
          return port;
        } catch (err) {
          lastErr = err;
        }
      }
    }
    throw new Error(
      `no passive port free in ${cfg.pasv_min}-${cfg.pasv_max} or the ${windows - 1} window(s) after it ` +
      `(${(lastErr as Error)?.message ?? lastErr}); set ftp.pasv_min and ftp.pasv_max to a free range`,
    );
  }

  function closePasv(st: CtrlState) {
    try { st.pasv?.server.stop(true); } catch {}
    if (st.pasv) usedPorts.delete(st.pasv.port);
    st.pasv = null;
    st.dataP = null;
  }

  const server = Bun.listen<CtrlState>({
    hostname: app.cfg.ftp.host,
    port: app.cfg.ftp.port,
    socket: {
      open(sock) {
        (sock.data as any) = { kind: "control", buf: "", user: "", authed: false, type: "I", cwd: "/", rnfr: null, fails: 0, pasv: null, dataP: null, pending: null } as CtrlState;
        reply(sock, "220 KFiles FTP ready");
      },
      async data(sock, chunk) {
        const st = (sock.data as any) as CtrlState | DataState;
        if (st.kind === "data") {
          const ctrl = st.ctrl;
          st.size += chunk.length;
          if (ctrl.pending?.mode === "stor" && ctrl.pending.writer) {
            ctrl.pending.hasher?.update(chunk);
            await ctrl.pending.writer.write(chunk);
          }
          return;
        }
        st.buf += chunk.toString("utf8");
        let idx: number;
        while ((idx = st.buf.indexOf("\r\n")) >= 0) {
          const line = st.buf.slice(0, idx);
          st.buf = st.buf.slice(idx + 2);
          if (!line) continue;
          try { await handleCommand(sock, st, line); } catch (err) {
            console.error("[kfiles] ftp command failed", line, err);
            reply(sock, "451 local error");
          }
        }
      },
      close(sock) {
        const st = (sock.data as any) as CtrlState | DataState | undefined;
        if (st?.kind === "data") st.ctrl.pending?.onDone?.();
        if (st?.kind === "control") closePasv(st);
      },
      error(_sock, err) { console.warn("[kfiles] ftp control connection error", err); },
    },
  });

  function reply(sock: any, line: string) { sock.write(line + "\r\n"); }

  async function ownerId(): Promise<string> {
    const row = db.query<{ id: string }, []>("SELECT id FROM users ORDER BY created_at LIMIT 1").get();
    if (!row) throw new Error("no owner");
    return row.id;
  }

  function resolveVirtual(cwd: string, arg: string): string {
    if (!arg) return normalisePath(cwd);
    const joined = arg.startsWith("/") ? arg : `${cwd === "/" ? "" : cwd}/${arg}`;
    return normalisePath(joined);
  }

  function findFile(userId: string, path: string): FileRow | null {
    const dir = path.slice(0, path.lastIndexOf("/")) || "/";
    const name = path.slice(path.lastIndexOf("/") + 1);
    const folder = folderByPath(app, userId, dir);
    if (!folder) return null;
    return db.query<FileRow, [string, string, string]>("SELECT * FROM files WHERE user_id = ? AND folder_id = ? AND name = ? AND deleted_at IS NULL").get(userId, folder.id, name) ?? null;
  }

  async function handleCommand(sock: any, st: CtrlState, line: string): Promise<void> {
    const sp = line.indexOf(" ");
    const cmd = (sp < 0 ? line : line.slice(0, sp)).toUpperCase();
    const arg = sp < 0 ? "" : line.slice(sp + 1);

    switch (cmd) {
      case "USER": st.user = arg; reply(sock, "331 Password required"); return;
      case "PASS": {
        // The HTTP login throttles guesses and compares in constant time; FTP did neither, so
        // the same password could be tried as fast as the socket allowed and the comparison
        // answered faster the earlier it differed. Both are fixed here: a slow refusal per
        // attempt, and the connection ends after five of them.
        if (st.fails >= 5) { reply(sock, "421 Too many attempts. Reconnect later."); sock.end(); return; }
        const userId = await ownerId();
        const expectedUser = app.cfg.ftp.user || "kfiles";
        const pw = app.cfg.ftp.password || "";
        let ok = false;
        if (st.user && st.user !== expectedUser) ok = false;
        else if (pw) ok = constantTimeEqual(arg, pw);
        else {
          const row = db.query<{ password_hash: string }, [string]>("SELECT password_hash FROM users WHERE id = ?").get(userId);
          ok = row ? await Bun.password.verify(arg, row.password_hash) : false;
        }
        if (!ok) {
          st.fails++;
          await Bun.sleep(250);
        }
        st.authed = ok;
        reply(sock, ok ? "230 Logged in" : "530 Login incorrect");
        return;
      }
      case "QUIT": reply(sock, "221 Bye"); sock.end(); return;
      case "NOOP": reply(sock, "200 ok"); return;
      case "SYST": reply(sock, "215 UNIX Type: L8"); return;
      case "FEAT": reply(sock, "211-Features:\r\n UTF8\r\n SIZE\r\n MDTM\r\n EPSV\r\n REST STREAM\r\n211 End"); return;
      case "TYPE": st.type = arg.toUpperCase().startsWith("A") ? "A" : "I"; reply(sock, "200 Type set"); return;
      case "MODE": reply(sock, "200 Mode set"); return;
      case "STRU": reply(sock, "200 Structure set"); return;
      case "PWD": reply(sock, `257 "${st.cwd}"`); return;
      case "CWD": {
        if (!st.authed) { reply(sock, "530 Log in first"); return; }
        const userId = await ownerId();
        const target = resolveVirtual(st.cwd, arg);
        const folder = folderByPath(app, userId, target);
        if (!folder) { reply(sock, "550 No such directory"); return; }
        st.cwd = folder.path;
        reply(sock, "250 Directory changed");
        return;
      }
      case "CDUP": {
        const up = st.cwd === "/" ? "/" : st.cwd.slice(0, st.cwd.lastIndexOf("/")) || "/";
        st.cwd = up;
        reply(sock, "250 Directory changed");
        return;
      }
      case "PASV": {
        if (!st.authed) { reply(sock, "530 Log in first"); return; }
        const port = dataListener(st);
        reply(sock, `227 Entering Passive Mode (${app.cfg.ftp.pasv_host.replace(/\./g, ",")},${(port >> 8) & 255},${port & 255})`);
        return;
      }
      case "EPSV": {
        if (!st.authed) { reply(sock, "530 Log in first"); return; }
        const port = dataListener(st);
        reply(sock, `229 Entering Extended Passive Mode (|||${port}|)`);
        return;
      }
      case "LIST": case "NLST": {
        if (!st.authed) { reply(sock, "530 Log in first"); return; }
        const userId = await ownerId();
        const dir = arg && !arg.startsWith("-") ? resolveVirtual(st.cwd, arg) : st.cwd;
        const folder = folderByPath(app, userId, dir);
        if (!folder) { reply(sock, "550 No such directory"); return; }
        const lines: string[] = [];
        if (cmd === "LIST") lines.push(`total ${db.query<{ n: number }, [string, string]>("SELECT COUNT(*) AS n FROM files WHERE user_id = ? AND folder_id = ? AND deleted_at IS NULL").get(userId, folder.id)?.n ?? 0}`);
        for (const f of db.query<FolderRow, [string, string]>("SELECT * FROM folders WHERE user_id = ? AND parent_id = ? AND deleted_at IS NULL ORDER BY name").all(userId, folder.id)) {
          lines.push(cmd === "NLST" ? f.name : `drwxr-xr-x 1 owner owner 0 Jan 01 00:00 ${f.name}`);
        }
        for (const f of db.query<FileRow, [string, string]>("SELECT * FROM files WHERE user_id = ? AND folder_id = ? AND deleted_at IS NULL ORDER BY name").all(userId, folder.id)) {
          lines.push(cmd === "NLST" ? f.name : `-rw-r--r-- 1 owner owner ${String(f.size).padStart(12)} Jan 01 00:00 ${f.name}`);
        }
        if (!st.dataP) { reply(sock, "425 Use PASV first"); return; }
        reply(sock, "150 Here comes the directory listing");
        const conn = await st.dataP;
        conn.write(lines.join("\r\n") + "\r\n");
        await conn.flush?.();
        conn.end();
        reply(sock, "226 Directory send OK");
        closePasv(st);
        return;
      }
      case "RETR": {
        if (!st.authed) { reply(sock, "530 Log in first"); return; }
        const userId = await ownerId();
        const target = resolveVirtual(st.cwd, arg);
        const file = findFile(userId, target);
        if (!file) { reply(sock, "550 No such file"); return; }
        if (!st.dataP) { reply(sock, "425 Use PASV first"); return; }
        // FTP is the one surface with no HTTP error to lean on, so it says the same thing in a
        // 550 rather than streaming whatever length the blob happens to be.
        const stored = statSync(app.blobs.blobPath(file.sha256), { throwIfNoEntry: false });
        if (!stored || stored.size !== file.size) {
          closePasv(st);
          reply(sock, stored
            ? `550 The stored copy of ${file.name} is damaged on the server: it holds ${stored.size} bytes and the file record expects ${file.size}`
            : "550 The stored bytes for this file are missing");
          return;
        }
        reply(sock, "150 Opening BINARY mode data connection");
        const conn = await st.dataP;
        let sent = 0;
        for await (const chunk of Bun.file(app.blobs.blobPath(file.sha256)).stream()) {
          conn.write(chunk);
          sent += chunk.length;
          if (sent % (4 * 1024 * 1024) < chunk.length) await conn.flush?.();
        }
        await conn.flush?.();
        conn.end();
        reply(sock, "226 Transfer complete");
        closePasv(st);
        app.emit("file.downloaded", { ownerId: userId, fileId: file.id, name: file.name, size: file.size, via: "ftp" });
        return;
      }
      case "STOR": case "APPE": {
        if (!st.authed) { reply(sock, "530 Log in first"); return; }
        if (!st.dataP) { reply(sock, "425 Use PASV first"); return; }
        const userId = await ownerId();
        const target = resolveVirtual(st.cwd, arg);
        const dir = target.slice(0, target.lastIndexOf("/")) || "/";
        const folder = folderByPath(app, userId, dir);
        if (!folder) { reply(sock, "550 No such directory"); return; }
        const name = safeName(target.slice(target.lastIndexOf("/") + 1));
        const tmp = join(app.dirs.tmp, `ftp-${Date.now()}-${Math.random().toString(36).slice(2)}`);
        mkdirSync(app.dirs.tmp, { recursive: true });
        const writer = Bun.file(tmp).writer();
        const hasher = newHasher();
        const finished = new Promise<void>((res) => {
          st.pending = { mode: "stor", writer, hasher, onDone: () => res() };
        });
        reply(sock, "150 Ok to send data");
        await st.dataP;
        await finished;
        await writer.end();
        const size = (await Bun.file(tmp).stat()).size;
        const sha = hasher.digestHex();
        const result = await ingestFile(app, { userId, folder, name, tmpPath: tmp, sha256: sha, size, source: "ftp" });
        st.pending = null;
        reply(sock, "226 Transfer complete");
        closePasv(st);
        console.log(`[kfiles] ftp STOR ${target} (${size} bytes, deduped=${result.deduped})`);
        return;
      }
      case "DELE": {
        if (!st.authed) { reply(sock, "530 Log in first"); return; }
        const userId = await ownerId();
        const file = findFile(userId, resolveVirtual(st.cwd, arg));
        if (!file) { reply(sock, "550 No such file"); return; }
        db.query("UPDATE files SET deleted_at = ? WHERE id = ?").run(now(), file.id);
        reply(sock, "250 Deleted");
        return;
      }
      case "MKD": {
        if (!st.authed) { reply(sock, "530 Log in first"); return; }
        const userId = await ownerId();
        const target = resolveVirtual(st.cwd, arg);
        try {
          const folder = createFolder(app, userId, target.slice(0, target.lastIndexOf("/")) || "/", target.slice(target.lastIndexOf("/") + 1));
          reply(sock, `257 "${folder.path}" created`);
        } catch (err) {
          // "already there" and "that name is not usable" are different answers, and a
          // client shows whichever one it gets.
          if (err instanceof HttpError && err.code === "exists") reply(sock, "550 Directory already exists");
          else reply(sock, `550 ${err instanceof Error ? err.message : "Could not create directory"}`);
        }
        return;
      }
      case "RMD": {
        if (!st.authed) { reply(sock, "530 Log in first"); return; }
        const userId = await ownerId();
        const folder = folderByPath(app, userId, resolveVirtual(st.cwd, arg));
        if (!folder || folder.path === "/") { reply(sock, "550 No such directory"); return; }
        db.query("UPDATE folders SET deleted_at = ? WHERE id = ?").run(now(), folder.id);
        reply(sock, "250 Removed");
        return;
      }
      case "RNFR": {
        if (!st.authed) { reply(sock, "530 Log in first"); return; }
        const userId = await ownerId();
        st.rnfr = resolveVirtual(st.cwd, arg);
        const exists = findFile(userId, st.rnfr) || folderByPath(app, userId, st.rnfr);
        reply(sock, exists ? "350 Ready for RNTO" : "550 No such file");
        return;
      }
      case "RNTO": {
        if (!st.authed || !st.rnfr) { reply(sock, "503 RNFR first"); return; }
        const userId = await ownerId();
        const target = resolveVirtual(st.cwd, arg);
        const file = findFile(userId, st.rnfr);
        if (file) {
          const dir = target.slice(0, target.lastIndexOf("/")) || "/";
          const folder = folderByPath(app, userId, dir);
          const from = db.query<FolderRow, [string]>("SELECT * FROM folders WHERE id = ?").get(file.folder_id)!;
          if (folder) {
            const name = safeName(target.slice(target.lastIndexOf("/") + 1));
            await app.blobs.unlink(userId, from.path, file.name);
            await app.blobs.link(userId, folder.path, name, file.sha256);
            db.query("UPDATE files SET folder_id = ?, name = ?, updated_at = ? WHERE id = ?").run(folder.id, name, now(), file.id);
            reply(sock, "250 Renamed");
            st.rnfr = null;
            return;
          }
        }
        reply(sock, "550 Could not rename");
        return;
      }
      case "SIZE": {
        const userId = await ownerId();
        const file = findFile(userId, resolveVirtual(st.cwd, arg));
        reply(sock, file ? `213 ${file.size}` : "550 No such file");
        return;
      }
      case "MDTM": {
        const userId = await ownerId();
        const file = findFile(userId, resolveVirtual(st.cwd, arg));
        if (!file) { reply(sock, "550 No such file"); return; }
        const d = new Date(file.updated_at * 1000).toISOString().replace(/[-:T]/g, "").slice(0, 14);
        reply(sock, `213 ${d}`);
        return;
      }
      default:
        reply(sock, "502 Command not implemented");
    }
  }

  console.log(`[kfiles] ftp listening on ${app.cfg.ftp.host}:${server.port}`);
  return {
    server,
    stop() { try { server.stop(true); } catch {} },
  };
}
