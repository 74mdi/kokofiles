import { afterAll, beforeAll, describe, expect, test } from "bun:test";
import { writeFileSync } from "node:fs";
import { join } from "node:path";
import { startTestServer, bytesOf } from "./helpers.ts";

let s: Awaited<ReturnType<typeof startTestServer>>;

/** A small FTP client over raw TCP: enough to exercise the server the way a real client would. */
class FtpClient {
  private buf = "";
  private lines: string[] = [];
  private wake: (() => void) | null = null;
  private closed = false;

  private constructor(private sock: any) {}

  static async connect(port: number, host = "127.0.0.1"): Promise<FtpClient> {
    let client: FtpClient;
    const sock = await Bun.connect({
      hostname: host,
      port,
      socket: {
        data(_s, chunk) {
          client.buf += chunk.toString("latin1");
          client.pump();
        },
        close() { client.closed = true; client.pump(); },
        error() { client.closed = true; client.pump(); },
      },
    });
    client = new FtpClient(sock);
    return client;
  }

  private pump() {
    let idx: number;
    while ((idx = this.buf.indexOf("\r\n")) >= 0) {
      this.lines.push(this.buf.slice(0, idx));
      this.buf = this.buf.slice(idx + 2);
    }
    if (this.wake) { const w = this.wake; this.wake = null; w(); }
  }

  private async readLine(timeoutMs = 5000): Promise<string> {
    const started = Date.now();
    while (this.lines.length === 0) {
      if (this.closed) throw new Error("ftp connection closed");
      if (Date.now() - started > timeoutMs) throw new Error("ftp read timeout");
      await new Promise<void>((r) => { this.wake = r; setTimeout(r, 25); });
    }
    return this.lines.shift()!;
  }

  async reply(): Promise<string> {
    const first = await this.readLine();
    if (/^\d{3}-/.test(first)) {
      const out = [first];
      while (true) {
        const line = await this.readLine();
        out.push(line);
        if (/^\d{3} /.test(line)) return out.join("\n");
      }
    }
    return first;
  }

  async cmd(line: string): Promise<string> {
    this.sock.write(line + "\r\n");
    return this.reply();
  }

  async pasv(): Promise<number> {
    const r = await this.cmd("PASV");
    const m = /\((\d+),(\d+),(\d+),(\d+),(\d+),(\d+)\)/.exec(r);
    if (!m) throw new Error(`bad PASV reply: ${r}`);
    return Number(m[5]) * 256 + Number(m[6]);
  }

  async stor(name: string, data: Uint8Array): Promise<void> {
    const port = await this.pasv();
    this.sock.write(`STOR ${name}\r\n`);
    const prelim = await this.reply();
    expect(prelim.startsWith("150")).toBe(true);
    const dataSock = await Bun.connect({
      hostname: "127.0.0.1",
      port,
      socket: { data() {}, open() {}, close() {}, error() {} },
    });
    dataSock.write(data);
    await dataSock.flush();
    dataSock.end();
    const done = await this.reply();
    expect(done.startsWith("226")).toBe(true);
  }

  async retr(name: string): Promise<Uint8Array> {
    const port = await this.pasv();
    this.sock.write(`RETR ${name}\r\n`);
    const prelim = await this.reply();
    expect(prelim.startsWith("150")).toBe(true);
    const chunks: Uint8Array[] = [];
    let done = false;
    const dataSock = await Bun.connect({
      hostname: "127.0.0.1",
      port,
      socket: {
        data(_s, chunk) { chunks.push(new Uint8Array(chunk)); },
        close() { done = true; },
        error() { done = true; },
      },
    });
    const started = Date.now();
    while (!done && Date.now() - started < 5000) await new Promise((r) => setTimeout(r, 10));
    dataSock.end();
    const fin = await this.reply();
    expect(fin.startsWith("226")).toBe(true);
    const total = chunks.reduce((n, c) => n + c.length, 0);
    const out = new Uint8Array(total);
    let off = 0;
    for (const c of chunks) { out.set(c, off); off += c.length; }
    return out;
  }

  async list(): Promise<string[]> {
    const port = await this.pasv();
    this.sock.write("LIST\r\n");
    const prelim = await this.reply();
    expect(prelim.startsWith("150")).toBe(true);
    let text = "";
    let done = false;
    const dataSock = await Bun.connect({
      hostname: "127.0.0.1",
      port,
      socket: { data(_s, chunk) { text += chunk.toString(); }, close() { done = true; }, error() { done = true; } },
    });
    const started = Date.now();
    while (!done && Date.now() - started < 5000) await new Promise((r) => setTimeout(r, 10));
    dataSock.end();
    await this.reply();
    return text.split("\r\n").filter(Boolean);
  }

  quit() { try { this.sock.write("QUIT\r\n"); this.sock.end(); } catch {} }
}

beforeAll(async () => {
  s = await startTestServer();
  await s.client.login();
});
afterAll(async () => { await s.stop(); });

describe("FTP over Bun.listen", () => {
  test("logs in with the owner password", async () => {
    const ftp = await FtpClient.connect(s.ftp!.server.port);
    const welcome = await ftp.reply();
    expect(welcome.startsWith("220")).toBe(true);
    expect((await ftp.cmd("USER kfiles")).startsWith("331")).toBe(true);
    expect((await ftp.cmd("PASS testpass123")).startsWith("230")).toBe(true);
    expect(await ftp.cmd("PWD")).toContain('"/"');
    ftp.quit();
  });

  test("rejects a wrong password", async () => {
    const ftp = await FtpClient.connect(s.ftp!.server.port);
    await ftp.reply();
    await ftp.cmd("USER kfiles");
    expect((await ftp.cmd("PASS nope")).startsWith("530")).toBe(true);
    ftp.quit();
  });

  test("a transfer still works when every port in the configured passive window is taken", async () => {
    // The shipped behaviour a person depends on: another FTP server, a second KFiles, or
    // anything else sitting in the passive window must not turn into "no passive port
    // free" on their screen. The server moves to the next window instead.
    // A random pair and hope was a test that depended on luck: on a runner that already had
    // 51098 taken, the setup threw EADDRINUSE and the test failed before it tested anything.
    // Try pairs until one is free, and say so plainly when none is.
    const held: any[] = [];
    let base = 0;
    for (let attempt = 0; attempt < 40 && held.length === 0; attempt++) {
      const candidate = 51000 + Math.floor(Math.random() * 800);
      try {
        held.push(Bun.listen({
          hostname: "0.0.0.0",
          port: candidate,
          socket: { data() {}, open() {}, close() {}, error() {} },
        }));
        held.push(Bun.listen({
          hostname: "0.0.0.0",
          port: candidate + 1,
          socket: { data() {}, open() {}, close() {}, error() {} },
        }));
        base = candidate;
      } catch {
        // Something else on this machine holds one of the pair. Let them go and try again.
        for (const listener of held.splice(0)) {
          try { listener.stop(true); } catch { /* already gone */ }
        }
      }
    }
    if (held.length === 0) {
      throw new Error("no free adjacent port pair for the passive window test");
    }
    const narrow = await startTestServer({ pasvMin: base, pasvMax: base + 1 });
    try {
      const ftp = await FtpClient.connect(narrow.ftp!.server.port);
      await ftp.reply();
      await ftp.cmd("USER kfiles");
      expect((await ftp.cmd("PASS testpass123")).startsWith("230")).toBe(true);

      const payload = new Uint8Array(64 * 1024 + 3);
      for (let i = 0; i < payload.length; i++) payload[i] = (i * 17 + 3) % 251;
      await ftp.stor("busy-window.bin", payload);
      const back = await ftp.retr("busy-window.bin");
      expect(back.length).toBe(payload.length);
      expect(Bun.CryptoHasher.hash("sha256", back, "hex")).toBe(Bun.CryptoHasher.hash("sha256", payload, "hex"));
      ftp.quit();
    } finally {
      await narrow.stop();
      for (const h of held) h.stop(true);
    }
  });

  test("five wrong passwords end the connection", async () => {
    const ftp = await FtpClient.connect(s.ftp!.server.port);
    await ftp.reply();
    await ftp.cmd("USER kfiles");
    for (let i = 0; i < 5; i++) {
      expect((await ftp.cmd(`PASS wrong-${i}`)).startsWith("530")).toBe(true);
    }
    // The HTTP login throttles guesses; FTP used to let the socket try forever.
    expect((await ftp.cmd("PASS wrong-again")).startsWith("421")).toBe(true);
  });

  test("RETR refuses a blob that lost bytes instead of sending a short file", async () => {
    const ftp = await FtpClient.connect(s.ftp!.server.port);
    await ftp.reply();
    await ftp.cmd("USER kfiles");
    await ftp.cmd("PASS testpass123");

    const payload = new Uint8Array(32 * 1024);
    for (let i = 0; i < payload.length; i++) payload[i] = (i * 13 + 5) % 251;
    await ftp.stor("ftp-damaged.bin", payload);

    // shorten the stored blob the way a crash or a full disk would
    const sha = Bun.CryptoHasher.hash("sha256", payload, "hex");
    const blob = join(s.app.dirs.files, sha.slice(0, 2), sha.slice(2, 4), sha);
    writeFileSync(blob, payload.slice(0, 1024));

    await ftp.pasv();
    const refused = await ftp.cmd("RETR ftp-damaged.bin");
    expect(refused.startsWith("550")).toBe(true);
    expect(refused).toContain("damaged on the server");
    expect(refused).toContain("1024");
    expect(refused).toContain(String(payload.length));
  });

  test("MKD, STOR, SIZE, RETR, LIST and DELE round-trip a real file", async () => {
    const ftp = await FtpClient.connect(s.ftp!.server.port);
    await ftp.reply();
    await ftp.cmd("USER kfiles");
    await ftp.cmd("PASS testpass123");

    expect((await ftp.cmd("MKD uploads")).startsWith("257")).toBe(true);
    expect((await ftp.cmd("CWD uploads")).startsWith("250")).toBe(true);

    const payload = new Uint8Array(2 * 1024 * 1024 + 7);
    for (let i = 0; i < payload.length; i++) payload[i] = (i * 31 + 7) % 251;
    await ftp.stor("ftp-roundtrip.bin", payload);

    expect((await ftp.cmd("SIZE ftp-roundtrip.bin")).trim()).toBe(`213 ${payload.length}`);
    expect((await ftp.cmd("MDTM ftp-roundtrip.bin")).startsWith("213")).toBe(true);

    const back = await ftp.retr("ftp-roundtrip.bin");
    expect(back.length).toBe(payload.length);
    expect(Bun.CryptoHasher.hash("sha256", back, "hex")).toBe(Bun.CryptoHasher.hash("sha256", payload, "hex"));

    const listing = await ftp.list();
    expect(listing.join("\n")).toContain("ftp-roundtrip.bin");

    // the same file is visible through the API, with the bytes intact
    const list = await s.client.call("GET", "/api/files?path=/uploads");
    expect(list.json.files.map((f: any) => f.name)).toContain("ftp-roundtrip.bin");
    const viaApi = await s.client.raw(`/api/files/${list.json.files[0].id}`);
    expect((await viaApi.arrayBuffer()).byteLength).toBe(payload.length);

    // an API upload is visible over FTP too
    const up = await s.client.call("POST", "/api/files/raw?path=/uploads&name=from-api.txt", bytesOf("api side"));
    expect(up.status).toBe(201);
    const names = await ftp.list();
    expect(names.join("\n")).toContain("from-api.txt");

    expect((await ftp.cmd("DELE from-api.txt")).startsWith("250")).toBe(true);
    const after = await s.client.call("GET", "/api/files?path=/uploads");
    expect(after.json.files.map((f: any) => f.name)).not.toContain("from-api.txt");
    ftp.quit();
  });
});
