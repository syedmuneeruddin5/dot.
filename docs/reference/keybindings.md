# Keybindings

The config file spells a key the way the PRD does — `Ctrl+.`, `Alt+Up` — and the window
matches it against `KeyboardEvent.key` values, which differ for the arrow keys.

Source: MDN `KeyboardEvent.key`, https://developer.mozilla.org/en-US/docs/Web/API/KeyboardEvent/key
Checked 2026-11-30 on WebView2 157.

| Config | `event.key` |
| --- | --- |
| `Ctrl+.` | `.` |
| `Alt+Up` | `ArrowUp` |
| `Alt+Down` | `ArrowDown` |
| `Alt+P` | `p` |
| `Alt+Left` | `ArrowLeft` |
| `Alt+Right` | `ArrowRight` |
| `Ctrl+Space` | `" "` |

`src/keybindings.ts` lowercases both sides and maps the four arrow names and `Space`, so
`Up` in the config matches `ArrowUp` in the DOM. Modifiers are compared exactly: a binding
without `Shift` does not fire while Shift is held.

The binding is read once at startup through the `get_keybindings` command. Changing it
needs a restart, like the rest of the config.
