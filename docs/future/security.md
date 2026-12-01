# Security hardening

Both settings below are wider than the app needs. They are a second lock, not a fix: the
window ships its own code, loads nothing remote and makes no network request. Tighten them
once the command list stops moving.

## Content security policy

`tauri.conf.json` sets `csp: null`. Candidate to test when the window is stable:

```
default-src 'self'; style-src 'self' 'unsafe-inline'; img-src 'self' data:; font-src 'self'
```

`'unsafe-inline'` is there because Motion writes inline `style` attributes. If a build works
without it, drop it.

## Capability scope

`capabilities/default.json` grants `core:default`, which covers the app, event, menu, tray,
window and webview plugins. The window actually calls `hide_window`, `quit`, `painted`,
`get_keybindings` and `get_ui`, and listens for `window-shown`. Replace the grant with that
set once Phases 5–9 have added their commands.
