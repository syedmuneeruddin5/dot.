# Persistence and logical days

Status: ready-for-agent
Phase: 5
Agreed: 2026-12-13

## Problem Statement

The list dies with the process. Hiding the window in cold mode destroys the webview, quitting ends the process, and nothing was ever written to disk, so every typed Item, split, merge, check and paste is lost the moment the window goes away. There is also no notion of a stored day: the window always shows the same in-memory list, so work after midnight cannot belong to the previous day, and there is nothing for the future History view to read.

## Solution

Each logical day is stored as one day file and loads back exactly as it was left: text, soft breaks, checked state, priority, manual order and timestamps. Edits are written while typing, debounced, and flushed whenever the app can go away — on hide, on exit and at rollover. The window opens on the current logical day; when the logical day has changed since the last open, the old list is flushed to its own day file, the new empty day is loaded, and only then is the window shown. A day with no text in it keeps no day file. A corrupt day file never crashes the app: it is renamed aside, logged, and the day opens empty. Day files older than the retention window are pruned at startup and on every open.

## User Stories

1. As the owner, I want the list I typed to survive hiding the window, so that dismissing it never loses work.
2. As the owner, I want the list to survive quitting the app, so that `Ctrl+Q`, the tray's Quit and `--quit` all behave the same.
3. As the owner, I want the list to survive a restart, so that opening dot tomorrow morning shows what I left yesterday.
4. As the owner, I want the list to survive the process being killed while hidden, so that a crash or a Task Manager kill costs nothing.
5. As the owner, I want every edit saved without a save button or a save gesture, so that the window stays chrome-free.
6. As the owner, I want splits and merges to persist as Items, so that the structure I built is the structure I get back.
7. As the owner, I want soft breaks inside an Item to persist, so that a multi-line Item comes back whole.
8. As the owner, I want paste to persist, so that a pasted list is still a list after a restart.
9. As the owner, I want checked Items to come back checked and dimmed, so that the day's progress is not undone by a restart.
10. As the owner, I want the manual order of Items to persist, so that the list reads the way I arranged it.
11. As the owner, I want each Item's priority to round-trip, so that Phase 8 needs no migration.
12. As the owner, I want each Item's created and updated times to survive a reload, so that timestamps mean what they say.
13. As the owner, I want work between midnight and the day start hour to count toward the previous day, so that a late night stays one day.
14. As the owner, I want the window to open on the new day once the day start hour has passed, so that each day starts from an empty list.
15. As the owner, I want yesterday's list kept intact after rollover, so that it can become history in Phase 9.
16. As the owner, I want a window left open across the rollover to stay on the old list until it is next opened, so that nothing changes under my hands.
17. As the owner, I want a day I only opened, never wrote in, to leave no file, so that history contains only days that had content.
18. As the owner, I want a day I emptied back to nothing to leave no file, so that deleting everything means the day did not happen.
19. As the owner, I want a corrupt or unreadable day file to leave the app running with an empty day, so that bad bytes never cost me the app.
20. As the owner, I want the corrupt file kept aside rather than deleted, so that I can inspect it if I care.
21. As the owner, I want only the last 30 logical days kept on disk, so that the folder does not grow forever.
22. As the owner, I want changing the day start hour to take effect at the next open as a normal rollover, so that the setting behaves predictably instead of rewriting past days.
23. As the owner, I want a dev build to write its own days folder, so that testing never touches the real list.
24. As the owner, I want the open animation to fill in the real list without a flash of the empty state or of yesterday's Items, so that opening feels like one motion.
25. As the owner, I want a failed save to be silent and retried, so that no dialog or marker ever appears in a window that must show only the list.
26. As the owner, I want a second launch to always reach the first instance, so that two processes never write the same day file.

## Implementation Decisions

- **Config**: `behavior.day_start_hour` (default `4`, valid `0`–`23`) and `behavior.history_retention_days` (default `30`, at least `1`) join the behavior section, with commented defaults like the rest of the file. Out-of-range values fall back to the default and produce a config note in the log, the same way other bad config values behave. A missing key uses the default.
- **Day arithmetic**: one pure function takes a wall-clock local datetime and the day start hour and returns the logical day's calendar date. It subtracts the hour from the wall clock and takes the date, never touching offsets, so DST gaps and overlaps cannot change the answer. It uses the `chrono` crate, which is already in the dependency tree, so no new crate is pulled in. Being pure, it is tested against fixed datetimes rather than the machine clock.
- **Day file**: the shape is unchanged from the PRD's v1 form. `schemaVersion` must be `1`; `day` must equal the file's date; `items` must be a non-empty array; every Item must have an id, a string text, a boolean done, a priority of `0`–`3`, and ISO timestamps. Unknown extra fields are ignored. A file dated differently from its name is corruption, not a silent load of the wrong day.
- **Storage module**: one module owns the days directory and every file operation. The directory is injected, so tests point it at a scratch folder. It exposes loading a day, saving a day, flushing, pruning, and the corrupt rename. Saving writes a temp file beside the target and renames it into place; a failed write leaves the previous file untouched. There is no `fsync`, which is a deliberate shortcut: an app kill cannot lose a save, a power cut can.
- **Corrupt handling**: bad JSON, an unknown or newer `schemaVersion`, wrong types, a mismatched `day`, or an empty `items` array all mean corrupt. The file is renamed `<name>.json.corrupt-<unix seconds>`, the reason is logged, and the day loads empty. Nothing is deleted.
- **Prune**: at startup and after every successful load, keep today plus the newest 29 day files before it. Delete only files whose names parse as dates. `.corrupt-*` files are never pruned. Future-dated files are left alone and do not count toward the 30, so a broken clock cannot push a real day off the shelf.
- **Rust holds the live list**: Rust keeps the loaded day, the latest snapshot of Items, and whether it is dirty. The frontend sends the whole list after every mutation; Rust replaces its snapshot, marks the day dirty and debounces the write by about 250 ms. A newer save replaces the pending payload and restarts the timer. There is no polling; the debounce is one one-shot timer.
- **Empty-day rule**: a day is written only when it is dirty and at least one Item contains text. If a day that was previously written ends up with no text anywhere, the save removes its day file instead of writing an empty one. Pressing Enter on an empty list does not count as text.
- **Flush**: writing the snapshot immediately, skipping the debounce. It runs after the window hides or is destroyed, before the process exits, and before a rollover loads the new day. Order matters on dismiss: the window goes away first, then Rust writes; nothing about the flush depends on the webview.
- **Rollover**: detected only in the show path, before the window is presented. Compute the logical day; if it differs from the loaded day, flush the loaded day under its own key, load the new day, prune, then show. The frontend is never asked to decide or announce a rollover. A window that stays open across the rollover keeps its list until the next open, as the PRD specifies.
- **Lifecycle lock**: the hybrid idle destroy is a check-then-act race and is fixed in this phase. Show, dismiss and the idle destroyer share one mutex held across their check-and-act sequences, so a show can never land between the destroyer's check and its destroy. The generation counter stays as the cheap "am I obsolete" test; the lock is what enforces it. The lock is never held across window creation.
- **Bridge contract**: two new commands, `get_today` and `save_day`, join the existing hide and quit commands.
  - `get_today` returns `{ day, items }` for the loaded day. It does not swap days.
  - `save_day` takes the whole `items` array. Rust stamps the day; the frontend never sends one.
  - `window-shown` stays payload-free; it means "re-read the day".
  - `hide_window` and `quit` flush the Rust snapshot synchronously.
- **Startup**: compute and load the current logical day and prune once, before any window exists, as the PRD requires.
- **Frontend hydration**: on mount and on every `window-shown`, the frontend calls `get_today` and replaces the store's Items. Rows are rendered only after the first answer arrives, so a warm window never paints yesterday's list for a frame. The card's 160 ms fade starts immediately, so the swap happens while the card is still transparent.
- **Frontend validation**: a Zod schema parses every `get_today` payload and rejects a malformed one loudly in the console rather than rendering garbage. TypeScript types alone are not trusted at the bridge.
- **Store**: gains one action that replaces Items from a loaded day, preserving order, ids, done, priority and timestamps. Loading must never produce an empty Items array; a loaded day with no Items is corruption and opens as the empty state's single empty Item. The store's existing "at least one Item" rule is unchanged.
- **Dev data**: alongside the existing dev config beside the code, a dev build uses a `days` folder at the repo root, which is added to `.gitignore`. A release build keeps the PRD's `%APPDATA%\dot\days` location. Nothing else in the path helper changes.
- **Logging**: log the day loaded, items loaded, the prune count, each corrupt rename with its reason, each rollover with old and new day, and any save failure. Nothing is logged per keystroke.
- **No schema migration**: only `schemaVersion` 1 exists; anything else is corrupt by the rule above. No migration code is written for a format that does not exist yet.

## Testing Decisions

- **Seam**: the highest seam is the storage module itself, with the days directory injected. Every persistence rule — round-trip, corruption, pruning, the day field matching the name, the empty-day rule, atomicity — is expressed through its public functions, so the whole feature is testable through one seam. The day function is a second, purely functional seam because it has no I/O at all. No test reaches into the Tauri commands, the window lifecycle or React rendering.
- **Frontend seam**: the existing store tests carry hydration and the blank-day rule; a small pure parse function around the Zod schema tests the bridge validation. This reuses the seams Phase 4 already has.
- **What makes a good test here**: only external behavior. Given a directory and a day, a saved list loads back equal; given a wall clock and an hour, the day is a date; given corrupt bytes, the corrupt file exists and the day loads empty; given 40 files, the 30 newest up to today survive. No test asserts on internal counters, file ordering or log output.
- **Day arithmetic matrix**: 03:59 and 04:00 with the default hour; 23:59 and 00:00; a month end; a year end; the spring-forward wall-clock gap; the autumn overlap; day start hour `0` and `23`; a day start hour changed mid-day producing the previous date.
- **Storage matrix**: round-trip of every Item field including soft breaks and priority; the Items array order; timestamps unchanged; save leaves no temp file behind; a failed write keeps the previous file readable; corrupt rename keeps the bytes and leaves the day empty; a mismatched `day` field is corrupt; an empty `items` array is corrupt; pruning keeps 30 and deletes older; pruning ignores `.corrupt-*` and future dates; saving a textless day deletes its file; saving a day with text replaces the file atomically.
- **Prior art**: the config unit tests in Rust for pure parsing and fallbacks, and the Vitest store and editing tests for behavior expressed as input and output. Follow their naming and arrangement.

## Out of Scope

- Undo and redo, and clearing the undo stack on a day change (Phase 6). Phase 5 only guarantees the hydration swap that Phase 6 hooks into.
- Moving Items with `Alt+Up`/`Alt+Down` (Phase 6).
- Acrylic and transparency (Phase 7).
- Priority ordering, group gaps and the checked-items sink (Phase 8).
- The History view, cards, copy-to-today and the 7-day window (Phase 9). Phase 5 only writes and prunes the files it will read.
- Any Settings UI for the two new config keys.
- Backups, export, encryption, and durability across a power cut.
- Migrating any `schemaVersion` other than 1.
- Non-Windows data locations beyond the existing path helper.

## Further Notes

- **Phase gate**: this is Phase 5 of the PRD's phase table. Build it, then stop and report before Phase 6. One `phase(5)` commit, with `Why:` and `How:`. Between checkpoints, `fix`, `docs`, `refactor` and `chore` commits are allowed.
- **Owner checks after the build**: type, kill the app, restart and find the data; change the system clock or `day_start_hour` and watch the rollover; inspect `days/` and confirm one file per day with content, none for untouched days; confirm the corrupt-file path by hand-editing one file; confirm hybrid hide and show around the idle destroy still work.
- **Documents already updated for this phase**: PRD §6.1 validating IPC payloads with Zod, PRD §6.6 giving dev builds their own days folder, `GLOSSARY.md` defining Flush, and ADR 0004 recording that Rust holds the live list. `PROGRESS.md` is updated in the phase commit.
- **Commands**: `pnpm test`, `pnpm lint`, `pnpm exec tsc --noEmit`, `pnpm build`, `cargo test`, `cargo fmt --check`, and `pnpm tauri dev` for the manual checks. A release check is `pnpm tauri build`.
- **Known shortcut**: no `fsync` on save, so a power cut can lose the most recent write while an app kill cannot. Leave a `shortcut:` comment at the write site naming that limit.
