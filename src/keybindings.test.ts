import { describe, expect, it } from "vitest";
import { parseBinding } from "./keybindings";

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
});
