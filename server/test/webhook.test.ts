import { afterAll, beforeAll, describe, expect, setDefaultTimeout, test } from "bun:test";
import { startTestServer, bytesOf, type Client } from "./helpers.ts";
import { deliverDue } from "../src/webhooks/dispatch.ts";
import { verify } from "../src/webhooks/sign.ts";

let s: Awaited<ReturnType<typeof startTestServer>>;
let c: Client;
let receiver: ReturnType<typeof Bun.serve>;
let received: { headers: Record<string, string>; body: string }[] = [];
let nextStatus = 200;

beforeAll(async () => {
  s = await startTestServer({ allowPrivateWebhooks: true });
  c = s.client;
  await c.login();
  receiver = Bun.serve({
    port: 0,
    async fetch(req) {
      const headers: Record<string, string> = {};
      for (const [k, v] of req.headers.entries()) headers[k] = v;
      received.push({ headers, body: await req.text() });
      return new Response("ok", { status: nextStatus });
    },
  });
});
afterAll(async () => {
  receiver.stop(true);
  await s.stop();
});

describe("inbound bot uploads", () => {
  test("one curl uploads a file inside the token's folder", async () => {
    const made = await c.call("POST", "/api/webhooks/tokens", { name: "bot", path: "/bot-uploads" });
    expect(made.status).toBe(201);
    const secret = made.json.secret;
    const res = await fetch(`${s.client.base}/hook/${secret}?path=/bot-uploads`, {
      method: "POST",
      headers: { "x-filename": "report.pdf" },
      body: bytesOf("%PDF-1.4 fake"),
    });
    expect(res.status).toBe(201);
    const body = await res.json();
    expect(body.file.name).toBe("report.pdf");
    const list = await c.call("GET", "/api/files?path=/bot-uploads");
    expect(list.json.files.map((f: any) => f.name)).toContain("report.pdf");
  });

  test("refuses a path outside the token's folder", async () => {
    const made = await c.call("POST", "/api/webhooks/tokens", { name: "scoped", path: "/bot-uploads" });
    const res = await fetch(`${s.client.base}/hook/${made.json.secret}?path=/elsewhere`, {
      method: "POST",
      headers: { "x-filename": "nope.txt" },
      body: "nope",
    });
    expect(res.status).toBe(403);
    expect((await res.json()).error).toBe("out_of_scope");
  });

  test("enforces the size cap before accepting the body", async () => {
    const made = await c.call("POST", "/api/webhooks/tokens", { name: "small", path: "/bot-uploads", max_bytes: 16 });
    const res = await fetch(`${s.client.base}/hook/${made.json.secret}`, {
      method: "POST",
      headers: { "x-filename": "big.txt" },
      body: bytesOf("x".repeat(64)),
    });
    expect(res.status).toBe(413);
  });

  test("disabled tokens and unknown tokens are refused, and every hit is logged", async () => {
    const made = await c.call("POST", "/api/webhooks/tokens", { name: "toggled", path: "/bot-uploads" });
    await c.call("PATCH", `/api/webhooks/tokens/${made.json.token.id}`, { enabled: false });
    const off = await fetch(`${s.client.base}/hook/${made.json.secret}`, { method: "POST", body: "x" });
    expect(off.status).toBe(403);
    const unknown = await fetch(`${s.client.base}/hook/not-a-token`, { method: "POST", body: "x" });
    expect(unknown.status).toBe(404);

    const log = await c.call("GET", `/api/webhooks/tokens/${made.json.token.id}/log`);
    expect(log.json.hits.map((h: any) => h.result)).toContain("disabled");
  });
});

describe("endpoint events", () => {
  // curl sends "events": "*" or "a,b"; the web client sends an array. The API
  // used to store the string as-is, and every reader that expected a list then
  // threw. One shape in, one shape out.
  test("events sent as a string come back as a list", async () => {
    const made = await c.call("POST", "/api/webhooks/endpoints", { name: "from curl", url: "https://example.com/hook", events: "*" });
    expect(made.status).toBe(201);
    expect(made.json.endpoint.events).toEqual(["*"]);

    const listed = await c.call("GET", "/api/webhooks/endpoints");
    expect(listed.json.endpoints[0].events).toEqual(["*"]);

    const two = await c.call("POST", "/api/webhooks/endpoints", { name: "two", url: "https://example.com/two", events: "file.uploaded, file.deleted" });
    expect(two.json.endpoint.events).toEqual(["file.uploaded", "file.deleted"]);

    const patched = await c.call("PATCH", `/api/webhooks/endpoints/${two.json.endpoint.id}`, { events: "file.trashed" });
    expect(patched.json.endpoint.events).toEqual(["file.trashed"]);

    const empty = await c.call("POST", "/api/webhooks/endpoints", { name: "empty", url: "https://example.com/empty" });
    expect(empty.json.endpoint.events).toEqual(["*"]);
  });
});

describe("outbound events", () => {
  // These wait on a real HTTP delivery to a local receiver. On a loaded runner that can
  // take longer than bun's five second default - it did on 2026-12-17, on a commit that
  // touched two markdown files - and a timeout here reads as a delivery that never
  // happened, which is a different and much worse claim.
  setDefaultTimeout(20000);

  test("a file upload delivers a signed event that verifies", async () => {
    received = [];
    nextStatus = 200;
    const ep = await c.call("POST", "/api/webhooks/endpoints", {
      name: "test receiver",
      url: `http://127.0.0.1:${receiver.port}/events`,
      events: ["file.uploaded"],
    });
    expect(ep.status).toBe(201);
    const secret = ep.json.secret;
    expect(secret.startsWith("whsec_")).toBe(true);

    const up = await c.call("POST", "/api/files/raw?path=/&name=event.txt", bytesOf("event payload"));
    expect(up.status).toBe(201);
    await deliverDue(s.app, 10);

    expect(received.length).toBe(1);
    const got = received[0];
    const body = JSON.parse(got.body);
    expect(body.type).toBe("file.uploaded");
    expect(body.data.name).toBe("event.txt");
    const ok = verify({
      id: got.headers["webhook-id"],
      timestamp: got.headers["webhook-timestamp"],
      body: got.body,
      secret,
      signature: got.headers["webhook-signature"],
    });
    expect(ok).toBe(true);
    const tampered = verify({
      id: got.headers["webhook-id"],
      timestamp: got.headers["webhook-timestamp"],
      body: got.body + " ",
      secret,
      signature: got.headers["webhook-signature"],
    });
    expect(tampered).toBe(false);
  });

  test("a 500 is retried, then delivered", async () => {
    received = [];
    nextStatus = 500;
    const ep = await c.call("POST", "/api/webhooks/endpoints", { url: `http://127.0.0.1:${receiver.port}/retry`, events: ["*"] });
    const id = ep.json.endpoint.id;
    await c.call("POST", "/api/files/raw?path=/&name=retry.txt", bytesOf("retry me"));
    await deliverDue(s.app, 10);
    let log = await c.call("GET", `/api/webhooks/endpoints/${id}/log`);
    expect(log.json.deliveries[0].state).toBe("pending");
    expect(log.json.deliveries[0].attempts).toBe(1);
    expect(log.json.deliveries[0].last_status).toBe(500);

    // force the next attempt to be due now
    s.db.query("UPDATE webhook_deliveries SET next_at = 0 WHERE endpoint_id = ?").run(id);
    nextStatus = 200;
    await deliverDue(s.app, 10);
    log = await c.call("GET", `/api/webhooks/endpoints/${id}/log`);
    expect(log.json.deliveries[0].state).toBe("delivered");
    expect(log.json.deliveries[0].attempts).toBe(2);
  });

  test("a 400 is not retried", async () => {
    received = [];
    nextStatus = 400;
    const ep = await c.call("POST", "/api/webhooks/endpoints", { url: `http://127.0.0.1:${receiver.port}/reject`, events: ["*"] });
    const id = ep.json.endpoint.id;
    await c.call("POST", "/api/files/raw?path=/&name=reject.txt", bytesOf("no retry"));
    await deliverDue(s.app, 10);
    const log = await c.call("GET", `/api/webhooks/endpoints/${id}/log`);
    expect(log.json.deliveries[0].state).toBe("dead");
    expect(log.json.deliveries[0].attempts).toBe(1);
    nextStatus = 200;
  });

  test("private addresses are refused unless the config allows them", async () => {
    const strict = await startTestServer({ allowPrivateWebhooks: false });
    try {
      await strict.client.login();
      const r = await strict.client.call("POST", "/api/webhooks/endpoints", { url: "http://127.0.0.1:9/x", events: ["*"] });
      expect(r.status).toBe(400);
      expect(r.json.error).toBe("unsafe_url");
    } finally {
      await strict.stop();
    }
  });
});
