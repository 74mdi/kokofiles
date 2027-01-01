import { describe, expect, test } from "bun:test";
import { readdirSync, readFileSync, statSync } from "node:fs";
import { join } from "node:path";
import { WEBHOOK_EVENTS } from "../src/webhook-events.ts";

const root = join(import.meta.dir, "..", "src");

function sources(dir: string, out: string[] = []): string[] {
  for (const entry of readdirSync(dir)) {
    const full = join(dir, entry);
    if (statSync(full).isDirectory()) sources(full, out);
    else if (full.endsWith(".ts")) out.push(full);
  }
  return out;
}

/**
 * Every event name the server emits, read from the source rather than from a list.
 *
 * The coverage of this guard is only as good as the emit form being uniform: it matches
 * `.emit("name")` written directly. An emit through a variable, or through a helper that
 * wraps emit, would slip past while this stayed green. So a new call form is a change that
 * has to extend this reader in the same commit, and this comment is here to say so.
 */
function emitted(): string[] {
  const names = new Set<string>();
  for (const file of sources(root)) {
    const text = readFileSync(file, "utf8");
    for (const match of text.matchAll(/\.emit\(\s*"([^"]+)"/g)) names.add(match[1]!);
  }
  return [...names].sort();
}

describe("webhook events", () => {
  test("every event the server emits is in the published list", () => {
    const missing = emitted().filter((name) => !(WEBHOOK_EVENTS as readonly string[]).includes(name));
    expect(missing).toEqual([]);
  });

  test("every published event is one the server emits", () => {
    const sent = emitted();
    const extra = WEBHOOK_EVENTS.filter((name) => !sent.includes(name));
    expect(extra).toEqual([]);
  });
});
