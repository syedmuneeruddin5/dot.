import { describe, expect, it } from "vitest";
import { matchesBinding, parseBinding } from "./keybindings";

describe("parseBinding", () => {
  it("reads modifiers and the key from the config spelling", () => {
    expect(parseBinding("Ctrl+.")).toEqual({
      ctrl: true,
      alt: false,
      shift: false,
      meta: false,
      key: ".",
    });
    expect(parseBinding("Ctrl+Shift+Z")).toEqual({
      ctrl: true,
      alt: false,
      shift: true,
      meta: false,
      key: "z",
    });
  });

  it("maps the PRD's arrow names to DOM key names", () => {
    expect(parseBinding("Alt+Up").key).toBe("arrowup");
    expect(parseBinding("Alt+Down").key).toBe("arrowdown");
  });

  it("maps Space to the DOM's space key", () => {
    expect(parseBinding("Ctrl+Space").key).toBe(" ");
  });
});

const key = (fields: Partial<KeyboardEvent>) =>
  ({
    ctrlKey: false,
    altKey: false,
    shiftKey: false,
    metaKey: false,
    ...fields,
  }) as KeyboardEvent;

describe("matchesBinding", () => {
  it("matches on the key and every modifier", () => {
    expect(matchesBinding(key({ key: ".", ctrlKey: true }), "Ctrl+.")).toBe(true);
    expect(matchesBinding(key({ key: ".", ctrlKey: true, shiftKey: true }), "Ctrl+.")).toBe(false);
    expect(matchesBinding(key({ key: ".", ctrlKey: false }), "Ctrl+.")).toBe(false);
  });

  it("compares letters case-insensitively", () => {
    expect(matchesBinding(key({ key: "Z", ctrlKey: true }), "Ctrl+z")).toBe(true);
  });

  it("matches the fixed undo and redo keys", () => {
    expect(matchesBinding(key({ key: "z", ctrlKey: true }), "Ctrl+Z")).toBe(true);
    expect(matchesBinding(key({ key: "z", ctrlKey: true, shiftKey: true }), "Ctrl+Z")).toBe(false);
    expect(matchesBinding(key({ key: "Z", ctrlKey: true, shiftKey: true }), "Ctrl+Shift+Z")).toBe(
      true,
    );
    expect(matchesBinding(key({ key: "y", ctrlKey: true }), "Ctrl+Y")).toBe(true);
  });
});
