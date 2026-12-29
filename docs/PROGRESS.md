# Progress

The current phase and the questions still waiting on the owner. Update both in the same commit as the phase.

## Phases

| Phase | Status | Commit | Note |
| --- | --- | --- | --- |
| 0 — Feasibility spike | done, signed off 2026-11-21 | `phase(0): feasibility spike` | throwaway code in `spike/`, report in `SPIKE-REPORT.md` |
| 1 — Foundation and shortcut window | done, signed off 2026-11-21 | `phase(1): foundation and the shortcut window` | app at the repo root, `spike/` deleted; opaque window, so the corners are square until Phase 7; config carries window, shortcut and logging only |
| 2 — Run modes and system integration | done, signed off 2026-11-22 | `phase(2): run modes and system integration` | `warm`, `cold`, `hybrid`; single instance; `--quit`; tray; autostart; shortcut-failure surface; show/hide/paint timings |
| 3 — Design direction and visual shell | done, signed off 2026-11-29 | `phase(3): design direction and the visual shell` | `DESIGN.md` created; Quiet direction, Instrument Sans items, Instrument Serif heading; static shell only |
| 4 — Editing engine | done, signed off 2026-12-01 | `phase(4): editing engine in memory` | in-memory only; no undo until Phase 6; check key from `[keybindings] toggle_done`; sign-off review fixes in `fix(4)` |
| 5 — Persistence and logical days | done, signed off 2026-12-14 | `phase(5): persistence and logical days` | day files per logical day; corrupt files kept aside; 30-day prune; dev `days/` at the repo root |
| 6 — Undo, redo and move | done, signed off 2026-12-14 | `phase(6): undo, redo and move` | app-level undo with 500 ms typing chunks and 100 steps; configurable move keys; fade, glide and reduced-motion snap |
| 7 — Acrylic background | done, signed off 2026-12-22 | `phase(7): acrylic background and rounded card` | acrylic + transparent rounded card; tint and shadow in config; dev/template config split |
| 8 - Priority and ordering | done, signed off 2026-12-30 | `phase(8): priority and ordering` | priorities 0-3, one display order, group boxes, circle styles and themes in config |
| 9 — History | not started | — | |

## Phase 1 outcome

Verified on this machine: release build creates the config and log, `--debug` attaches to the console, the shortcut registers, the window lands at the computed spot on the mouse's monitor, `Esc` and focus loss hide, `Ctrl+Q` quits, a size/anchor change survives a restart, and a broken config falls back to defaults without being rewritten. The owner accepted the square card until Phase 7 and the TypeScript pin at `~6.0.3`. Placement on a second monitor stays unverified — this machine has one.

## Phase 2 outcome

Built: `warm`, `cold` and `hybrid` from `behavior.run_mode`, including hybrid's WebView2 low memory target and `hybrid_idle_destroy_minutes`; single instance (second launch shows the window, `--quit` stops it); tray with Open, disabled Settings, Quit, toggled by `ui.show_tray_icon`; autostart reconciled from `startup.launch_at_login` (dev builds skip it); shortcut registration failure logged and surfaced in the tray tooltip and menu; `show`, `hide` and `paint` timings in the log. PRD §6.12 forbids polling and periodic wakeups, so hybrid's single one-shot idle wake needs no exception.

Verified on this machine, release build via `pnpm tauri build`, hidden and measured 60 s after hiding: hybrid 100.5 MB total with 44–61 ms paint; warm 331.3 MB; cold 13.7 MB with no webview processes and ~470–520 ms paint. Second launch shows the window; `Esc` hides (cold destroys); hybrid destroys after its idle minutes and recreates on the next show; blur hides; `--quit` exits; autostart writes and removes the Run entry; the config falls back on an unknown `run_mode` and a negative idle time. A bare `cargo build --release` embeds the dev URL and shows "localhost refused to connect" — use `pnpm tauri build` (recorded in `docs/reference/tauri-windows.md`).

Not verified here: clicking the tray menu (the icon is created and the handlers are wired), a real shortcut-registration failure (this machine did not own the test key at the time), and the feel of each mode by eye — all owner checks. The Run entry was removed again after testing; `startup.launch_at_login = true` is the default, so the next launch registers `src-tauri\target\release\dot.exe`. Add `launch_at_login = false` under `[startup]` to keep it off.

## Phase 3 outcome

Built: `DESIGN.md`, the static shell in `src/App.tsx` and `src/styles.css` — Quiet direction, Instrument Sans Items, Instrument Serif heading, the 560×420 window, hardcoded sample Items, the empty state, the quiet scrollbar, a 160 ms open and an instant hide. Instrument Sans and Instrument Serif are bundled as woff2 with their OFL licences; `motion` added. No editing and no persistence. Deferred options are in `docs/future/customization.md`.

Verified: `pnpm lint`, `pnpm build`, and the owner's look-and-feel checks across the refinement rounds (direction, both faces, checkbox, heading, scrollbar, hover, open motion). The empty state cannot be reached until Phase 4 supplies data.

## Phase 4 outcome

Built: Zustand list state in `src/store.ts` (the §6.6 Item shape, one Item minimum); pure split, merge and paste math in `src/editing.ts` with Vitest tests; the generic binding matcher in `src/keybindings.ts`; caret-line measurement in `src/caret.ts`; `[keybindings] toggle_done` in Rust config with a `get_keybindings` command; one auto-growing textarea per Item (`field-sizing: content`); `Enter` split, `Shift+Enter` soft break, `Backspace` merge and delete, `Up`/`Down` across wrapped lines then Items, `Ctrl+.` from config, plain-text paste, the empty state. No persistence; the list dies with the process. Native textarea undo is suppressed (ADR 0002) until Phase 6, and the empty space below the list does nothing.

Verified by hand in `pnpm tauri dev`: typing into the empty state, `Enter` split, `Shift+Enter` growing one Item, `Up`/`Down` moving within a wrapped Item and then to the neighbouring Item at the right end, `Backspace` merge and empty-Item delete with the caret where the PRD says, and `Ctrl+.` checking and dimming the row. Also `pnpm test` (9 tests at the time; 25 after the sign-off review), `pnpm lint`, `pnpm exec tsc --noEmit`, `pnpm build`, `cargo fmt --check`, `cargo test` (8 tests at the time, 9 after). Still owner checks: paste by hand, `Ctrl+Z` doing nothing, and the feel of the wrap and the check motion.

`DESIGN.md` no longer lists the 1.06 s caret blink: the native textarea caret replaced the fake one. The shadow of the old caret (`--caret`) stays as the textarea's `caret-color`.

Row spacing was reduced to `--row-pad-y: 5px` with `--row-height: 34px` in `DESIGN.md` and `src/styles.css`; those two tokens are the knob for the gap between Items. The spellcheck underline is `ui.spellcheck`, off by default and read through the `get_ui` command. A dev build now reads its config at the repo root (now the tracked `config.dev.toml`), while a release build still reads `%APPDATA%\dot\config.toml`.

The sign-off review found one Phase 4 defect, fixed in `fix(4)`: a hidden window kept its DOM focus, so warm and hybrid reopened with the caret still in the last Item, against PRD §5.2; the show handler now blurs first. The review also read the checkbox as stealing focus, which is the owner's intent — clicking a box moves focus to it so the textarea's caret disappears — and that is kept. Also: `Ctrl+Space` now parses as a binding, `Up`/`Down` with a selection collapse it rather than jumping Items, each textarea has an accessible name, and `src/store.test.ts` pins the split, merge, remove, paste and toggle caret offsets (25 frontend tests).

Deferred from that review, most likely to bite first: hybrid's idle destroy checks the generation and then destroys, so a show in that gap can lose its window (`lib.rs` `schedule_idle_destroy`); warm mode logs and returns when its window is gone, so a lost window is unrecoverable until restart; nothing flushes list state on hide or exit yet, which Phase 5 must add; the CSP and the capability grant stay loose until `docs/future/security.md` is built; `keybindings.move_up`/`move_down` from PRD §6.8 belong to Phase 6.

At sign-off the owner closed the doc gaps the review found: `DESIGN.md` now states the 28px minimum thumb and the 4px bottom track inset, and PRD §6.2 describes the immediate hide instead of a `request-hide` handshake that never existed.

## Phase 5 outcome

Built: `behavior.day_start_hour` (default 4) and `behavior.history_retention_days` (default 30) in the Rust config; `src-tauri/src/day.rs` logical-day math (local wall clock minus the hour, so DST cannot change the answer); `src-tauri/src/storage.rs` owning `days/<YYYY-MM-DD>.json` with `schemaVersion` 1, the PRD §6.6 shape, atomic temp-write-then-rename saves, the empty-day delete rule, corrupt or unreadable files renamed `.corrupt-<unix>` and logged, and retention pruning; `src-tauri/src/live.rs` as the Rust-held snapshot with one 250 ms debounce timer and a flush; load and prune at startup; rollover only in the show path; one lifecycle mutex shared by show, dismiss and the hybrid idle destroyer; `get_today` and `save_day` on the bridge; Zod validation in `src/bridge.ts`; hydration on mount and on every `window-shown` with rows gated on the answer; and a whole-list save after every mutation. Dev builds write `days/` at the repo root (ignored); a release build keeps `%APPDATA%\dot\days`.

Verified: `cargo test` (45), `pnpm test` (38), `pnpm lint`, `pnpm exec tsc --noEmit`, `pnpm build`, `cargo fmt --check`. A dev smoke run logged the day loaded, pruned 0 files and created the hidden window. The two-axis review found two spec defects (an empty day rejected by Zod; a warm window able to paint yesterday's list) and two data-safety gaps (an unreadable file could be overwritten; a failed rollover flush could drop the old snapshot); all four are fixed, and the debounce is one restarted timer as the spec says.

Not verified here: the three hide modes and the idle destroy on a release build, the feel of the open with a stored list, and the release-build `--debug` log. Owner checks from the spec: type, hide, kill and restart; change the clock or `day_start_hour` and watch the rollover; inspect `days/` for one file per day with content; hand-edit a file to see the corrupt path; and check hybrid hide/show around the idle destroy.

One fix after sign-off (`fix(5)`): a loaded day drops every Item whose text has no visible characters, so the blank row left behind before a hide does not come back on reopen; a load with no visible text opens as the empty state. PRD §5.2 records the rule. The day file may keep a blank row until the next edit; storage already deletes a file whose Items are all blank.

Known shortcut: saves have no `fsync`, so an app kill cannot lose a save but a power cut can. The `shortcut:` comment at the write site names that limit.

Signed off by the owner on 2026-12-14.

## Phase 6 outcome

Built: app-level undo and redo in `src/store.ts` — one recorder before every change, typing grouped by a 500 ms pause, structural actions as their own step, a 100-step cap, the Caret stored in each snapshot (a delete restores it at the offset it had), and both stacks cleared when the logical day changes or a load arrives with no day key; fixed `Ctrl+Z`, `Ctrl+Shift+Z` and `Ctrl+Y` handled at the window with or without a caret; `Alt+Up`/`Alt+Down` move from `[keybindings] move_up`/`move_down`; the list glides to a move and a removed row fades while its neighbours close the gap, while a new row appears at once and undo/redo snap; reduced motion turns the fade and glide off. Motion values live in `src/motion.ts`; the checkbox transition is unchanged.

Verified: `pnpm test` (62), `pnpm lint`, `pnpm exec tsc --noEmit`, `pnpm build`, `cargo test` (46), `cargo fmt --check`.

Not verified here: the fade, the glide and the reduced-motion snap by eye, and the React key wiring in the real window. Owner checks from the spec: undo across a delete, a split, a paste and a check; redo after each; typing chunk boundaries by pause and by `Enter`; hide and reopen, then undo; `Alt+Up` and `Alt+Down` at both edges and on a checked Item; the fade while typing; the glide while holding the key; reduced motion; and whether `Alt+Up` reaches the page in the packaged window.

At sign-off the owner closed the doc gaps: PRD §9 Phase 6 now says "remove and move"; PRD §6.7 records the 500 ms chunk, the Caret in each snapshot, the 100-step cap, the same-day rule and the clear when a load has no day key; `DESIGN.md` gains the List motion rows (remove 100 ms and 140 ms gap close, move 140 ms, add instant, undo, redo and reduced motion instant).

Signed off by the owner on 2026-12-14.

## Pointer behavior outcome

Built: pointer zones on an Item in `src/App.tsx` and `src/styles.css`. The whole Item height is the hit area. The checkbox column toggles the check; outside that column, the right 40% of the Item width toggles the check and the rest edits the text. The pointer is a hand over the check area, an I-beam over the text area and an arrow over the right 40%. A quick second click in the right 40% is ignored, so a double-click toggles once and does not focus or edit the text. The checkbox keeps its standard two-click toggle. The experiment variant badge, the `/` shortcut and variant A were removed. PRD §5.2 records the rules.

Verified: `pnpm test` (62), `pnpm lint`, `pnpm exec tsc --noEmit`, `pnpm build`, `cargo fmt --check`, and checks in the real window for the 40% boundary, the vertical padding above and below, the three pointer shapes, the double-click behavior and `/` typing as a normal character.

Signed off by the owner on 2026-12-20.

## Code review outcome

Review of the whole code after the pointer-behavior sign-off. Fixed the certain defects:

- Frontend: keydown and paste are ignored while the loaded day is in flight and an older `get_today` answer is dropped, so a keystroke or undo cannot land on the old list; `Enter` with a selection deletes the selected text instead of moving it to the new Item; `Backspace` on an Item with only spaces or soft breaks deletes it, matching "no visible text"; a check by pointer uses the current caret (tracked by `onSelect`) instead of the clicked row's stale selection, and redo restores a moved caret; the last caret survives a same-day reopen for redo; a paste that changes nothing records no undo step and keeps redo; `Space`/`Enter` on a focused checkbox reaches the button instead of inserting or jumping.
- Rust: `Alt+F4`/close request quits like `Ctrl+Q` (flush, log, exit); `save` refuses an Item that `load` would reject; a day whose unreadable file could not be moved aside is blocked from being saved over; corrupt-copy names use milliseconds; a failed debounced save retries on the next timer tick; a `show` on an already-visible window only takes focus (no reload, no lost caret); the logging comment matches the always-stdout target.

Verified: `pnpm test` (68), `pnpm lint`, `pnpm exec tsc --noEmit`, `pnpm build`, `cargo test` (49), `cargo fmt --check`. Not verified in the real window: the fixed keyboard and pointer interactions, `Alt+F4` quitting, and the visible-window second launch.

Open items that need the owner were deferred on 2026-12-21. They are not scheduled.

## Phase 7 outcome

Built: transparent frameless window with acrylic on every creation — set on the builder so the first page load already sees it, and checked with `platform::apply_acrylic` (`window_vibrancy::apply_acrylic` directly, because Tauri's `set_effects` swallows the error) so the fallback flag is honest; shadow always on; CSS 8px rounded card (`--card-radius`); `html` and `body` transparent and `#root` the tinted card. New config keys `[window] tint = "#0e0e0f"`, `tint_opacity = 0.8`, `shadow = true`: tint accepts only `#rrggbb`, opacity is clamped 0–1, `shadow = false` logs a note and stays on. `get_window_look` reports tint, opacity and whether acrylic applied; on false the card falls back to a solid tint. Config split: `src-tauri/config.template.toml` (was `config.default.toml`, compiled in as `CONFIG_TEMPLATE`) and the tracked dev file `config.dev.toml` (was the gitignored root `config.toml`), with `paths::dev_config_file()` and `paths::installed_config_file()`; both files carry short role comments. `config.dev.toml` gained the missing `move_up`/`move_down` keys and the new window keys. Docs updated: `DESIGN.md`, `PRD.md` §6.8, `docs/reference/driving-dot-on-windows.md`, `docs/reference/tauri-windows.md`.

Verified: `cargo test` (53), `pnpm test` (68), `pnpm lint`, `pnpm exec tsc --noEmit`, `pnpm build`, `cargo fmt --check`, and a release build via `pnpm tauri build`. On this machine acrylic applied without a warning and the card showed the blurred desktop with rounded corners. Release numbers, hidden 60 s after a hide, all `dot` + WebView2 processes: hybrid 116.5 MB idle (6 webview processes) and 56.7 ms paint (Phase 2: 100.5 MB, 44–61 ms; spike: 108.0–109.3 MB, 42.9–60.9 ms); warm 347.1 MB and 55.4 ms paint (Phase 2: 331.3 MB; spike: 357.6 MB, 37.8–59.0 ms); cold 27.7–29.7 MB idle with 0 webview processes and 432.5 ms paint on the second press (696.2 ms on the first press right after launch) (Phase 2: 13.7 MB, ~470–520 ms; spike: 13.2 MB, 545.9–578.0 ms). Acrylic adds about 16 MB of idle Working Set in every mode.

The two-axis review found one timing risk: the acrylic flag was stored only after the window was built, so a cold page could read `false` before it was set; the builder now sets the effect at creation and the direct call only verifies support. The review also removed a duplicate warning and moved one reference note out of phase narration.

Not verified here: the solid fallback on a machine without acrylic (the branch is only reachable when `apply_acrylic` returns an error), the look on varied wallpapers, and the owner checks from the spec. The dev config rename changed the owner's local `config.toml` to the tracked `config.dev.toml`. The owner's installed `%APPDATA%\dot\config.toml` is an older minimal file (no `[behavior]`, `[startup]` or new `[window]` keys), so it uses the defaults; it was restored after the measurements, and the autostart Run entry was turned off again after testing.

Signed off by the owner on 2026-12-22. `tint_opacity = 1` gives a fully solid card over acrylic (the pre-Phase-7 dark look, now with rounded corners).

## Phase 8 outcome

Built: Priority values 0–3 (None, Low, Medium, High) on the existing day-file `priority` field with no schema change or migration; one display order in `src/store.ts` - High, Medium, Low, None, with unchecked before checked inside each group and otherwise stable. Load sorts into that order. Check puts the checked Item at the top of its group's checked part; uncheck and Priority cycle land at the boundary between the unchecked and checked parts of the group; split and paste inherit the source Priority and leave checked sources' new unchecked Items in the unchecked part. Moves swap one displayed slot, adopt the neighbour's Priority across a group edge, refuse the checked/unchecked wall inside a group except that an unchecked Item above the checked part joins the next group and a checked Item below the unchecked part joins the previous group, and refuse any move that would break the order. Each is one undo step; snapshots cover Priority and order, and undo/redo still snap. `Alt+P` from `[keybindings] cycle_priority` and a 34px circle button cycle None → High → Medium → Low → None without moving the Caret or affecting the row; double-clicking the circle cycles twice; blank Items show no circle and ignore the key. Config adds `ui.priority_theme` (`classic` default, `twilight`, `ember`), `ui.priority_circle` (`coin` default, `flat`, `satin`), and `ui.right_zone_check` (`false` default: the whole row except the checkbox edits text; `true` restores the right-40% click-to-check zone). The preview-only live switch shortcuts and status label are removed. Priority values are case-insensitive with a log note on fallback; the startup log prints the resolved theme, circle style and right-zone setting. `src/styles.css` carries the Priority tokens, theme hues, circle recipes, 4% group tint boxes with 10px gaps and 8px radii, row hover overlay, and 120ms reveal/tint/dim and 140ms glide with reduced-motion snap.

Verified: `pnpm test` (90), `pnpm lint`, `pnpm exec tsc --noEmit`, `pnpm build`, `cargo test` (57), `cargo fmt --check`, and a release build via `pnpm tauri build` whose `--debug` startup log printed `cycle_priority="Alt+P" priority_theme=classic priority_circle=coin right_zone_check=false ... level=DEBUG console=true`. The autostart Run entry, created by that release run, was removed again, and the owner's minimal installed config was left as it was.

Group boxes are drawn as contiguous row tints with radius on the group's first and last rows, not as separate wrapper elements, so React keys, focus and Caret survive moves between groups. The two-axis review unified the display-order comparator and added an `instant` motion assertion; the storage round-trip test now covers Priority 1, 2 and 3.

Not verified here: the owner checks from the spec - circle click and `Alt+P` on checked, unchecked and blank Items; check, uncheck and cycle landing across groups; split and paste from checked and unchecked Items; moves within groups, across group edges and into walls; undo after each; all three circle styles and three themes by editing config and restarting; 10px gaps, group boxes, 8px hover radius, circle position, None ring, checked retention, reduced motion, and Caret/focus retention on circle clicks. Doc edits for `PRD.md`, `DESIGN.md` and `GLOSSARY.md` are applied.

Signed off by the owner on 2026-12-30.

## Open questions

| Phase | Question | Status |
| --- | --- | --- |
| 0 | Numeric targets: hotkey-to-visible latency, idle RAM | answered: hybrid 108–109 MB idle, 43–61 ms to paint; warm 357.6 MB, 38–59 ms; cold 13.2 MB, 546–578 ms |
| 0 | Check-done binding | answered: `Ctrl+.`; `Alt+Space` is owned by another app on this machine |
| 0 | Window size and vertical anchor | answered: 560×420, centre at 42% of the work area; signed off |
| 2 | Default run mode | answered: `hybrid` (owner accepts hybrid and cold; hybrid paints like warm) |
| 3 | Visual direction: agent proposes 2–3, owner picks | answered: Quiet; Instrument Sans for Items, Instrument Serif for the heading; square checkbox; no strikethrough |
| 4 | `Backspace` at the start of a non-empty item merges it into the previous | answered: merge, caret at the join |
| 4 | Multi-line paste becomes multiple items | answered: one Item per line, split at the caret, plain text, one trailing newline dropped, interior blank lines kept |
| 4 | `Shift+Enter` | answered: a soft break inside the Item; `Enter` alone splits |
| 4 | Clicking the empty space below the list | answered: nothing — no new Item, no caret |
| 4 | `Enter` inside a checked Item | answered: the new Item starts unchecked |
| 4 | Undo in Phase 4 | answered: native textarea undo suppressed; app-level undo arrives in Phase 6 |
| 4 | Caret on open goes to the end of the last item | answered: no caret on open; `Enter` puts the caret at the end of the last item |
| 8 | Where an unchecked item returns to | answered: the bottom of the unchecked part of its Priority group |
| 8 | Priority cycle order | answered: None → High → Medium → Low → None |
| 9 | Copy-to-today: checked state, and whether empty days appear | open |
| review | Lifecycle lock is held while blocking main-thread window calls run; a main-thread `show`/`dismiss` (tray Open, focus loss, hide command) can deadlock against a hotkey `show`. Move lifecycle work to one worker or remove getters from under the lock? | deferred 2026-12-21 |
| review | `destroy()` only queues the close, so a `show` in that gap finds the dying window; overlapping cold shows can also both call `window::create`. Track creation/destruction state? | deferred 2026-12-21 |
| review | On every `window-shown` the rows unmount until `get_today` returns; if that blink is visible, keep old rows painted while edits stay blocked? | deferred 2026-12-21 |
| review | A read error that is not `NotFound` still moves the day file aside if the rename succeeds. Leave it in place and block saving instead? | deferred 2026-12-21 |
| review | `behavior.hybrid_idle_destroy_minutes` has no upper bound: a huge value leaves a sleeping thread per hide. Cap it, and at what value? | deferred 2026-12-21 |
| review | Right-40% double-click debounce is 400 ms; Windows double-click time is often 500 ms. Keep 400 ms or read the system value? | deferred 2026-12-21 |
| review | With no caret, `AltGr` keys (reported as Ctrl+Alt) and dead-key sequences are ignored by the window keydown handler. Support them? | deferred 2026-12-21 |
