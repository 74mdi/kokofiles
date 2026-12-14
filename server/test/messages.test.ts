// Every sentence the server can hand a person, read straight out of the source.
//
// The client shows an HttpError's message as it is (see web/src/ui.ts personMessage), so a
// code that ships without a sentence is a generic line on someone's screen. This walks the
// source for the two shapes that carry a message and checks each one reads like a sentence
// rather than like a log line or a form field.
import { describe, expect, test } from "bun:test";
import { readdirSync, readFileSync, statSync } from "node:fs";
import { join } from "node:path";

const ROOT = new URL("../src/", import.meta.url).pathname;

function sources(dir: string): string[] {
  const out: string[] = [];
  for (const name of readdirSync(dir)) {
    const path = join(dir, name);
    if (statSync(path).isDirectory()) out.push(...sources(path));
    else if (name.endsWith(".ts")) out.push(path);
  }
  return out;
}

/** errorResponse(404, "code", "sentence") and new HttpError(404, "code", "sentence"). */
function messages(): { where: string; message: string }[] {
  const found: { where: string; message: string }[] = [];
  const pattern = /(?:errorResponse|new HttpError)\(\s*[^,]+,\s*("[^"]*"|`[^`]*`)\s*,\s*("[^"]*"|`[^`]*`)/g;
  for (const path of sources(ROOT)) {
    const text = readFileSync(path, "utf8");
    for (const match of text.matchAll(pattern)) {
      found.push({ where: `${path.slice(ROOT.length)}:${text.slice(0, match.index).split("\n").length}`, message: match[2].slice(1, -1) });
    }
  }
  return found;
}

describe("the sentences the server sends", () => {
  const all = messages();

  test("there are messages to check", () => {
    expect(all.length).toBeGreaterThan(30);
  });

  test("each one ends in a full stop", () => {
    const wrong = all.filter((m) => !/[.!?]$/.test(m.message.replace(/\$\{[^}]*\}/g, "X")));
    expect(wrong.map((m) => `${m.where}: ${m.message}`)).toEqual([]);
  });

  test("none of them is a code, a stack or an errno", () => {
    const leaks = all.filter((m) =>
      /\bE[A-Z]{3,}\b/.test(m.message) || // ENOENT, EACCES, ECONNREFUSED
      /\b[A-Z]+_[A-Z_]+\b/.test(m.message) || // a SCREAMING_CONSTANT in a sentence
      /\b(undefined|null|NaN)\b/.test(m.message) ||
      / at .*:\d+:\d+/.test(m.message) || // a stack frame
      /^[a-z_]+$/.test(m.message)); // a bare code like not_found
    expect(leaks.map((m) => `${m.where}: ${m.message}`)).toEqual([]);
  });

  test("none of them is a form field talking", () => {
    // "Upload still missing 2 chunk(s)." is the server's version of "1 item(s)": the
    // plural is the writer's job, not the reader's.
    const formish = all.filter((m) => /\(s\)/.test(m.message) || /\bitem\(s\)/i.test(m.message));
    expect(formish.map((m) => `${m.where}: ${m.message}`)).toEqual([]);
  });

  test("the sentences a person actually meets are in the list", () => {
    const text = all.map((m) => m.message).join("\n");
    for (const phrase of [
      "Sign in first.",
      "This link has expired.",
      "The disk is full. Nothing was saved for this request.",
      "The stored bytes for this file are missing.",
      "That password did not work.",
    ]) {
      expect(text).toContain(phrase);
    }
  });
});
