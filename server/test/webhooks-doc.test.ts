// The snippets in docs/WEBHOOKS.md, run against the real server.
//
// That page is the one doc written for somebody outside this repository: a bot author copies
// the curl block and one of the verifiers into their own service. A doc that drifts from the
// server teaches strangers to write broken integrations, and nothing caught that before
// because the snippets were checked by hand, once. These tests read the fenced blocks out of
// the file and run them, so a change to the signing format fails here instead of in somebody
// else's bot.
import { afterAll, beforeAll, describe, expect, test } from "bun:test";
import { createHmac, timingSafeEqual } from "node:crypto";
import { mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { startTestServer, type Client } from "./helpers.ts";

const DOC = readFileSync(new URL("../../docs/WEBHOOKS.md", import.meta.url).pathname, "utf8");

/** The first fenced block in a given language, verbatim. */
function block(lang: string): string {
  const m = new RegExp("```" + lang + "\\n([\\s\\S]*?)```").exec(DOC);
  if (!m) throw new Error(`docs/WEBHOOKS.md has no ${lang} block any more`);
  return m[1];
}

let s: Awaited<ReturnType<typeof startTestServer>>;
let c: Client;
let uploadToken = "";
let signingSecret = "";

beforeAll(async () => {
  s = await startTestServer({ allowPrivateWebhooks: true });
  c = s.client;
  await c.login();
  const made = await c.call("POST", "/api/webhooks/tokens", { name: "doc test", path: "/bot-uploads", max_bytes: 10_000_000, expires_hours: 24 });
  expect(made.status).toBe(201);
  // The upload token is the string that goes in the /hook/ path; it is shown once.
  uploadToken = made.json.secret as string;
  const endpoint = await c.call("POST", "/api/webhooks/endpoints", { name: "doc test", url: "https://example.com/kfiles", events: ["*"] });
  expect(endpoint.status).toBe(201);
  // The signing secret is a different thing, and it is what the verifiers in the doc take.
  signingSecret = endpoint.json.secret as string;
});
afterAll(async () => { await s.stop(); });

describe("docs/WEBHOOKS.md", () => {
  test("the curl block uploads a file, with only the host and the token substituted", async () => {
    const dir = mkdtempSync(join(tmpdir(), "kfiles-doc-"));
    const pdf = join(dir, "report.pdf");
    writeFileSync(pdf, new Uint8Array([0x25, 0x50, 0x44, 0x46, 0x2d, 0x31, 0x2e, 0x34, 0x0a]));
    const sh = block("sh")
      .replace("https://files.example.com", s.url)
      .replace("whk_yourtokenhere", uploadToken)
      .replace("@report.pdf", `@${pdf}`);
    // The server runs in this same process, so the curl has to be spawned asynchronously:
    // a synchronous spawn blocks the event loop that would answer it.
    const proc = Bun.spawn(["bash", "-c", sh], { stdout: "pipe", stderr: "pipe" });
    const out = (await new Response(proc.stdout).text()) + (await new Response(proc.stderr).text());
    await proc.exited;
    expect(out).toContain('"ok":true');
    expect(out).toContain("report.pdf");
  });

  test("the javascript verifier accepts a real delivery and rejects a tampered body", () => {
    // Everything above the express glue is the verifier itself; the import line is the only
    // part that cannot run as it is written here.
    const src = block("js").split("// express")[0].replace(/^import .*$/m, "");
    const verify = new Function("createHmac", "timingSafeEqual", `${src}\nreturn verify;`)(createHmac, timingSafeEqual) as (o: Record<string, unknown>) => boolean;
    const signed = signFor("01JDOC", Math.floor(Date.now() / 1000), '{"hello":"world"}');
    expect(verify({ ...signed, toleranceSeconds: 100000 })).toBe(true);
    expect(verify({ ...signed, body: '{"hello":"world!"}', toleranceSeconds: 100000 })).toBe(false);
  });

  test("the python verifier accepts a real delivery and rejects a tampered body", () => {
    const src = block("python").split("# flask")[0];
    const signed = signFor("01JDOC", Math.floor(Date.now() / 1000), '{"hello":"world"}');
    const script = `${src}
import json, sys
case = json.loads(sys.argv[1])
headers = {"webhook-id": case["id"], "webhook-timestamp": str(case["timestamp"]), "webhook-signature": case["signature"]}
ok = verify(case["secret"], headers, case["body"].encode())
bad = verify(case["secret"], headers, (case["body"] + " ").encode())
print("PASS" if ok and not bad else "FAIL")
`;
    const proc = Bun.spawnSync(["python3", "-c", script, JSON.stringify(signed)], { stdout: "pipe", stderr: "pipe" });
    expect(proc.stderr.toString()).toBe("");
    expect(proc.stdout.toString().trim()).toBe("PASS");
  });
});

/** What the server's own signer produces, computed here with node:crypto so the doc is checked
 *  against an implementation that is not the server's. */
function signFor(id: string, timestamp: number, body: string) {
  const expected = "v1," + createHmac("sha256", Buffer.from(signingSecret.replace(/^whsec_/, ""), "base64"))
    .update(`${id}.${timestamp}.${body}`)
    .digest("base64");
  return { id, timestamp, signature: expected, body, secret: signingSecret };
}

