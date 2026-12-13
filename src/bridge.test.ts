import { afterEach, describe, expect, it, vi } from "vitest";
import { parseDay } from "./bridge";

const item = {
  id: "item-0",
  text: "reply to Sarah",
  done: false,
  priority: 2,
  createdAt: "2026-12-01T00:00:00.000Z",
  updatedAt: "2026-12-01T00:00:00.000Z",
};

const good = { day: "2026-12-13", items: [item] };

const error = vi.spyOn(console, "error").mockImplementation(() => {});

afterEach(() => error.mockClear());

describe("parseDay", () => {
  it("keeps a good payload as it arrived", () => {
    expect(parseDay(good)).toEqual(good);
  });

  it("accepts an empty items array", () => {
    const empty = { day: "2026-12-13", items: [] };

    expect(parseDay(empty)).toEqual(empty);
  });

  it("ignores unknown fields", () => {
    const parsed = parseDay({ ...good, extra: true, items: [{ ...item, extra: 1 }] });

    expect(parsed).toEqual(good);
  });

  it.each([
    ["not an object", "day"],
    ["a missing day", { items: [item] }],
    ["text that is not a string", { ...good, items: [{ ...item, text: 1 }] }],
    ["a done that is not a boolean", { ...good, items: [{ ...item, done: "no" }] }],
    ["a priority above 3", { ...good, items: [{ ...item, priority: 4 }] }],
    ["a fractional priority", { ...good, items: [{ ...item, priority: 1.5 }] }],
    ["an id that is not a string", { ...good, items: [{ ...item, id: null }] }],
    ["a missing timestamp", { ...good, items: [{ ...item, createdAt: undefined }] }],
  ])("rejects %s and logs", (_name, payload) => {
    expect(parseDay(payload)).toBeNull();
    expect(error).toHaveBeenCalled();
  });
});
