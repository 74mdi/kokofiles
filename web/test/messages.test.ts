// One rule for what a person reads when something fails, tested at the choke point.
import { afterEach, describe, expect, test } from "bun:test";
import { ApiError } from "../src/api.ts";
import { personMessage } from "../src/ui.ts";

const realConsole = console.error;
let logged: unknown[] = [];
afterEach(() => { console.error = realConsole; });

function captureConsole(): void {
  logged = [];
  console.error = (...args: unknown[]) => { logged.push(args); };
}

describe("personMessage", () => {
  test("uses the server's own sentence, because it was written for a person", () => {
    expect(personMessage(new ApiError(400, "bad_json", "The request body was not valid JSON."), "fallback")).toBe(
      "The request body was not valid JSON.",
    );
  });

  test("keeps a sentence this client threw on purpose", () => {
    expect(personMessage(new Error("A share link points at one file."), "fallback")).toBe("A share link points at one file.");
  });

  test("turns a timeout into the sentence a person needs", () => {
    expect(personMessage(new DOMException("timed out", "TimeoutError"), "fallback")).toContain("did not answer in time");
  });

  test("does not print a bug's own text on the screen, and does log it", () => {
    captureConsole();
    const bug = new TypeError("Cannot read properties of undefined (reading 'length')");
    const shown = personMessage(bug, "Could not load this folder.");
    expect(shown).toBe("Could not load this folder.");
    expect(shown).not.toContain("undefined");
    expect(logged).toHaveLength(1);
  });

  test("a thrown non-Error does not become its own toString on the screen", () => {
    captureConsole();
    expect(personMessage({ weird: true }, "Could not save.")).toBe("Could not save.");
    expect(logged).toHaveLength(1);
  });
});
