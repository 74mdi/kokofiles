// The web client's request layer: the one place that knows about auth, timeouts and what a
// failed call means. Every screen trusts it to turn a bad answer into a sentence, so these
// tests are about the paths that would otherwise fail silently.
import { afterEach, beforeEach, describe, expect, test } from "bun:test";
import { ApiError, api, request, setUnauthorizedHandler } from "../src/api.ts";

const realFetch = globalThis.fetch;
let calls: { url: string; init: RequestInit }[] = [];

function stub(handler: (url: string, init: RequestInit) => Response | Promise<Response>): void {
  calls = [];
  globalThis.fetch = (async (url: unknown, init: unknown) => {
    calls.push({ url: String(url), init: (init ?? {}) as RequestInit });
    return handler(String(url), (init ?? {}) as RequestInit);
  }) as typeof fetch;
}

const json = (body: unknown, status = 200) =>
  new Response(JSON.stringify(body), { status, headers: { "content-type": "application/json" } });

beforeEach(() => { setUnauthorizedHandler(() => {}); });
afterEach(() => { globalThis.fetch = realFetch; });

describe("request", () => {
  test("carries the session cookie, which is the only credential the web client has", async () => {
    stub(() => json({ ok: true }));
    await request("/api/auth/state");
    expect(calls[0].init.credentials).toBe("same-origin");
  });

  test("labels a string body as JSON, and leaves a caller's own header alone", async () => {
    stub(() => json({ ok: true }));
    await request("/api/folders", { method: "POST", body: JSON.stringify({ name: "x" }) });
    await request("/api/upload", { method: "POST", body: "raw", headers: { "content-type": "text/plain" } });
    const header = (init: RequestInit) => new Headers(init.headers).get("content-type");
    expect(header(calls[0].init)).toBe("application/json");
    expect(header(calls[1].init)).toBe("text/plain");
  });

  test("keeps the server's code and sentence when a call is refused", async () => {
    stub(() => json({ error: "bad_json", message: "The request body was not valid JSON." }, 400));
    const err = (await request("/api/settings", { method: "PATCH", body: "{" }).catch((e) => e)) as ApiError;
    expect(err).toBeInstanceOf(ApiError);
    expect(err.status).toBe(400);
    expect(err.code).toBe("bad_json");
    expect(err.message).toBe("The request body was not valid JSON.");
  });

  test("an error with no body still says which status it was", async () => {
    stub(() => new Response("", { status: 500 }));
    const err = (await request("/api/files").catch((e) => e)) as ApiError;
    expect(err.status).toBe(500);
    expect(err.code).toBe("error");
    expect(err.message).toBe("Request failed (500).");
  });

  test("a body that is not JSON does not throw a parse error over the real message", async () => {
    stub(() => new Response("upstream said no", { status: 502 }));
    const err = (await request("/api/files").catch((e) => e)) as ApiError;
    expect(err.status).toBe(502);
    expect(err.message).toBe("Request failed (502).");
  });

  test("a 401 tells the app to sign in, and still fails the call", async () => {
    let told = 0;
    setUnauthorizedHandler(() => { told += 1; });
    stub(() => json({ error: "unauthorized", message: "Sign in again." }, 401));
    const err = (await request("/api/files").catch((e) => e)) as ApiError;
    expect(told).toBe(1);
    expect(err.status).toBe(401);
  });

  test("an unreachable server is an offline message, not an unhandled crash", async () => {
    stub(() => { throw new TypeError("Failed to fetch"); });
    const err = (await request("/api/files").catch((e) => e)) as ApiError;
    expect(err.code).toBe("offline");
    expect(err.status).toBe(0);
    expect(err.message).toContain("could not be reached");
  });

  test("a server that never answers becomes a timeout with the budget in it", async () => {
    stub(() => { throw new DOMException("timed out", "TimeoutError"); });
    const err = (await request("/api/files", { timeoutMs: 5000 }).catch((e) => e)) as ApiError;
    expect(err.code).toBe("timeout");
    expect(err.message).toContain("5 s");
  });

  test("a good answer comes back parsed", async () => {
    stub(() => json({ files: [], folders: [] }));
    const body = await request<{ files: unknown[] }>("/api/files?path=/");
    expect(body.files).toEqual([]);
  });
});

describe("the calls the screens make", () => {
  test("creating a share posts the file id and the options to /api/shares", async () => {
    stub(() => json({ share: { id: "s1", slug: "abc" } }));
    await api.createShare("file-1", { expires_hours: 24, password: "sesame" });
    expect(calls[0].url).toBe("/api/shares");
    expect(calls[0].init.method).toBe("POST");
    expect(JSON.parse(String(calls[0].init.body))).toEqual({ file_id: "file-1", expires_hours: 24, password: "sesame" });
  });

  test("revoking a share deletes that one share", async () => {
    stub(() => json({ ok: true }));
    await api.revokeShare("s1");
    expect(calls[0].url).toBe("/api/shares/s1");
    expect(calls[0].init.method).toBe("DELETE");
  });

  test("the listing request carries the folder it asked for, and a page cap", async () => {
    stub(() => json({ files: [], folders: [], path: "/proj" }));
    await api.list("/proj");
    expect(calls[0].url).toContain("path=%2Fproj");
    expect(calls[0].url).toContain("limit=2000");
  });
});
