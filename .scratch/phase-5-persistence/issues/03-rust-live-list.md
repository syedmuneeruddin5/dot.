# 03 — Rust live list, commands and lifecycle

Status: resolved
Type: task
Blocked by: 02

Spec: `../spec.md` — sections "Rust holds the live list", "Flush", "Rollover", "Lifecycle lock", "Bridge contract", "Startup", "Logging". ADR 0004. PRD §6.2, §6.10.

## Scope

All in `src-tauri/src/lib.rs` unless noted. `storage.rs` and `day.rs` are done; change them only if a real defect shows.

- Managed state beside `Config`: the injected `Storage` and one mutex-held list state (`day: NaiveDate`, `items: Vec<Item>`, `dirty: bool`, a save-generation counter). `item` type comes from `storage`.
- Startup, inside `.setup`, before any window exists: compute the logical day from `behavior.day_start_hour`, load it, prune with `behavior.history_retention_days`, log day, item count and prune count.
- Commands:
  - `get_today` → `{ day: String (YYYY-MM-DD), items }` for the loaded day. Never swaps days.
  - `save_day { items }` → replace the snapshot, mark dirty, bump the generation and spawn one 250 ms one-shot timer thread. If the generation still matches when it fires, write through `Storage`; on success clear dirty; on failure keep dirty and log with `log::error!`. A newer `save_day` replaces the payload and restarts the timer. No polling.
  - `hide_window` and `quit` flush the snapshot synchronously, then do what they do now.
- Flush helper: if dirty, write the loaded day now, clear dirty, bump the generation so a pending timer is stale. Log failures.
- Dismiss: perform the hide/destroy first, then flush. The flush must not depend on the webview.
- Quit: flush, then log and exit. Tray Quit, `Ctrl+Q`, `--quit` and the single-instance `--quit` path all reach it.
- Rollover in `show` only, before `present`: compute the logical day; if it differs, flush the old day under its own key, load the new day, prune, log old and new day. The frontend is never asked.
- Lifecycle lock: one mutex shared by `show`, `dismiss` and the hybrid idle destroyer, held across each check-and-act sequence. Keep the generation counter as the cheap obsolete test. Never hold the lock across `window::create`; bump the generation before creating, then re-take the lock to present after creation. A show must never land between the destroyer's check and its destroy.
- Idle destroyer: after a successful destroy, flush.
- `RunEvent::Exit`: flush too, before the logger flush.
- Logging exactly: day loaded with item count, prune count, each corrupt rename (already in storage), each rollover with old and new day, any save failure. Nothing per keystroke.

## Acceptance

- `cargo test`, `cargo fmt --check` pass.
- Existing behaviour holds: hide in all three modes, idle destroy, quit paths, `--quit` with no running instance, paint timing.
- No frontend change in this ticket.

## Owner-visible risk to note in the report

Cold mode destroys the webview on hide; the flush must run after the destroy call, not before, and must not touch the window.
