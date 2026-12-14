import { describe, expect, test } from "bun:test";
import { csvEscape, toCsv } from "../src/util.ts";

describe("csv escaping", () => {
  test("a plain value is written as itself", () => {
    expect(csvEscape("notes.txt")).toBe("notes.txt");
    expect(csvEscape(12)).toBe("12");
    expect(csvEscape(null)).toBe("");
  });

  test("a comma, a quote or a newline gets the whole cell quoted", () => {
    expect(csvEscape("a,b")).toBe('"a,b"');
    expect(csvEscape('he said "hi"')).toBe('"he said ""hi"""');
    expect(csvEscape("line one\nline two")).toBe('"line one\nline two"');
  });

  test("a value a spreadsheet would run as a formula is neutralised, and still quoted when it has to be", () => {
    expect(csvEscape('=HYPERLINK("http://example.test","open")')).toBe(`"'=HYPERLINK(""http://example.test"",""open"")"`);
    expect(csvEscape("+1")).toBe("'+1");
    expect(csvEscape("-1")).toBe("'-1");
    expect(csvEscape("@SUM(A1)")).toBe("'@SUM(A1)");
  });

  test("an empty table still writes its header, so a reader can tell it apart from a broken file", () => {
    expect(toCsv([], ["name", "size"])).toBe("name,size\n");
    expect(toCsv([])).toBe("");
  });
});
