// The copy path: "Link copied" that appears when nothing was copied is worse than no
// message at all, so the two ways a copy can fail are pinned here.
import { afterEach, describe, expect, test } from "bun:test";
import { copyText } from "../src/ui.ts";

const realNavigator = globalThis.navigator;
const realDocument = (globalThis as any).document;

function clipboard(writeText: () => Promise<void>): void {
  Object.defineProperty(globalThis, "navigator", {
    value: { clipboard: { writeText } }, configurable: true, writable: true,
  });
}

afterEach(() => {
  Object.defineProperty(globalThis, "navigator", { value: realNavigator, configurable: true, writable: true });
  (globalThis as any).document = realDocument;
});

describe("copyText", () => {
  test("reports true when the clipboard took the text", async () => {
    clipboard(async () => {});
    expect(await copyText("https://example.test/s/abc")).toBe(true);
  });

  test("falls back to a selection, and reports what the fallback did", async () => {
    clipboard(async () => { throw new Error("no async clipboard on this origin"); });
    let selected = false;
    (globalThis as any).document = {
      createElement: () => ({
        style: {}, value: "", className: "",
        setAttribute: () => {},
        select: () => { selected = true; },
        remove: () => {},
      }),
      body: { append: () => {} },
      execCommand: () => true,
    };
    expect(await copyText("https://example.test/s/abc")).toBe(true);
    expect(selected).toBe(true);
  });

  test("says false when both routes fail, so the message can be honest", async () => {
    clipboard(async () => { throw new Error("blocked"); });
    (globalThis as any).document = {
      createElement: () => ({ style: {}, value: "", className: "", setAttribute: () => {}, select: () => {}, remove: () => {} }),
      body: { append: () => {} },
      execCommand: () => { throw new Error("not allowed"); },
    };
    expect(await copyText("https://example.test/s/abc")).toBe(false);
  });
});
