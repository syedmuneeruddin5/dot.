export type Binding = {
  ctrl: boolean;
  alt: boolean;
  shift: boolean;
  meta: boolean;
  key: string;
};

/** The PRD spells arrows `Up`; the DOM calls them `ArrowUp`. Space is `" "`, not `"space"`. */
const KEY_ALIASES: Record<string, string> = {
  up: "arrowup",
  down: "arrowdown",
  left: "arrowleft",
  right: "arrowright",
  space: " ",
};

/** Reads the config spelling — `Ctrl+.`, `Alt+Up` — into flags and a DOM key. */
export function parseBinding(binding: string): Binding {
  const parts = binding.split("+").map((part) => part.trim().toLowerCase());
  const key = parts.pop() ?? "";
  const modifiers = new Set(parts);

  return {
    ctrl: modifiers.has("ctrl") || modifiers.has("control"),
    alt: modifiers.has("alt"),
    shift: modifiers.has("shift"),
    meta: modifiers.has("meta") || modifiers.has("win") || modifiers.has("cmd"),
    key: KEY_ALIASES[key] ?? key,
  };
}

export function matchesBinding(event: KeyboardEvent, binding: string): boolean {
  const parsed = parseBinding(binding);
  return (
    event.ctrlKey === parsed.ctrl &&
    event.altKey === parsed.alt &&
    event.shiftKey === parsed.shift &&
    event.metaKey === parsed.meta &&
    event.key.toLowerCase() === parsed.key
  );
}
