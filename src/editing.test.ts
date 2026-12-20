import { describe, expect, it } from "vitest";
import { mergeText, pasteToItems, splitAt } from "./editing";

describe("splitAt", () => {
  it("splits at the caret", () => {
    expect(splitAt("reply to Sarah", 6)).toEqual({ before: "reply ", after: "to Sarah" });
  });

  it("removes selected text when splitting across a selection", () => {
    expect(splitAt("hello world", 6, 11)).toEqual({ before: "hello ", after: "" });
  });

  it("handles both ends and out-of-range carets", () => {
    expect(splitAt("abc", 0)).toEqual({ before: "", after: "abc" });
    expect(splitAt("abc", 3)).toEqual({ before: "abc", after: "" });
    expect(splitAt("abc", 99)).toEqual({ before: "abc", after: "" });
  });
});

describe("mergeText", () => {
  it("joins without a separator, so the caret sits at the join", () => {
    expect(mergeText("reply to ", "Sarah")).toBe("reply to Sarah");
    expect(mergeText("", "Sarah")).toBe("Sarah");
  });
});

describe("pasteToItems", () => {
  it("keeps a single line inside the Item", () => {
    expect(pasteToItems("Sarah", "reply to ", " today")).toEqual(["reply to Sarah today"]);
  });

  it("splits lines into Items around the caret", () => {
    expect(pasteToItems("one\ntwo\nthree", "before ", " after")).toEqual([
      "before one",
      "two",
      "three after",
    ]);
  });

  it("normalises CRLF and drops one trailing newline", () => {
    expect(pasteToItems("one\r\ntwo\r\n", "", "")).toEqual(["one", "two"]);
  });

  it("keeps interior blank lines", () => {
    expect(pasteToItems("one\n\ntwo", "", "")).toEqual(["one", "", "two"]);
  });
});
