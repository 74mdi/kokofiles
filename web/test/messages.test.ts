// One rule for what a person reads when something fails, tested at the choke point.
import { afterEach, describe, expect, test } from "bun:test";
import { ApiError } from "../src/api.ts";
import { countOf, personMessage } from "../src/ui.ts";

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

describe("one failure, one notice", () => {
  test("the same sentence twice is one notice with one dismiss", async () => {
    const { notify, dismissNotice } = await import("../src/ui.ts");
    const first = notify({ tone: "bad", title: "The server could not be reached. Check the connection and try again." });
    const second = notify({ tone: "bad", title: "The server could not be reached. Check the connection and try again." });
    expect(second).toBe(first);
    dismissNotice(first);
    const third = notify({ tone: "bad", title: "The server could not be reached. Check the connection and try again." });
    expect(third).not.toBe(first);
  });

  test("a different sentence is still its own notice", async () => {
    const { notify, dismissNotice } = await import("../src/ui.ts");
    const a = notify({ tone: "bad", title: "That folder was not created: The disk is full." });
    const b = notify({ tone: "bad", title: "The server could not be reached. Check the connection and try again." });
    expect(b).not.toBe(a);
    dismissNotice(a); dismissNotice(b);
  });
});

test("the Test ping toast cannot carry a TypeError's text", () => {
  // web/src/views/webhooks.ts asks personMessage the same way for a ping that threw.
  const said = personMessage(new TypeError("x is not a function at ping (webhooks.ts:81)"), "Could not send the ping.");
  expect(said).toBe("Could not send the ping.");
  expect(said).not.toContain("webhooks.ts");
});

test("a count reads as a sentence, not as a form field", () => {
  expect(countOf(1, "file")).toBe("1 file");
  expect(countOf(2, "file")).toBe("2 files");
  expect(countOf(0, "item")).toBe("0 items");
  expect(countOf(3, "file")).not.toContain("(s)");
});
