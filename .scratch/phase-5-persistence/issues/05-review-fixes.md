# 05 — Review fixes

Status: resolved
Type: task
Blocked by: 01, 02, 03, 04

Fixes from the Phase 5 two-axis review.

## Must fix

1. **`src/bridge.ts`: an empty `items` array is not malformed.** Remove `.min(1)`. A fresh or newly rolled-over day legitimately returns `items: []`; the store already opens that as one blank Item. Update `src/bridge.test.ts`: an empty array parses, and drop it from the rejection rows. Keep every other check.
2. **`src/App.tsx`: reset hydration on every show.** In the `window-shown` listener set `hydrated` false before `hydrate()` runs, so a warm window never paints yesterday's Items during the rollover fade, and a keystroke in that gap cannot reach the old list. The mount path already starts with `hydrated` false.
3. **`src-tauri/src/storage.rs`: an unreadable day file must never be overwritten.** On a read error other than `NotFound`, rename the path to `<day>.json.corrupt-<unix seconds>`, log the reason, and return empty — the same protection as bad JSON. Add a test that puts a directory at the day path, calls `load`, and asserts the original path is gone and the day is empty.
4. **`src-tauri/src/live.rs`: a rollover must not throw away a failed save.** After `write`, if the old day is still dirty, keep the old day and its Items and return `None`; a later hide/quit flush or the next show retries. Add a test: block the temp path, snapshot yesterday, roll over, and assert `get()` still reports yesterday with its Items.
5. **Prune on every open.** Extract one helper in `lib.rs` that computes the logical day and prunes, and call it from `open_day` and from `show` after `roll_over`, before presenting. Remove the two `.max(1)` guards now that `config::validate` normalises the value. Log the count at info only when it is above zero; at debug when zero.
6. **One poisoned-lock helper.** Make the `lib.rs` `lock` helper generic over `Mutex<T>` and use it for `Runtime.show_started`, `painted` (drop the `unwrap`) and `LiveList::lock`; delete the duplicate in `live.rs`.
7. **One debounce timer, not a thread per save.** `LiveList` gains a "timer alive" flag: `snapshot` starts the timer only when none is alive. The timer thread sleeps 250 ms and, if a newer snapshot arrived, sleeps again; when the generation is unchanged it writes and clears the flag. `flush` keeps writing immediately. This matches the spec's "one one-shot timer" and "restarts the timer". Update the live tests for the new signatures; keep the staleness and failed-save coverage.

## Do not change

- The extra `live.rs` tests: they cover the Rust-owned list rules the storage seam cannot express.
- `history_retention_days` fallback in config.
- The `LiveList` rollover test that keeps the list on the same day.

## Acceptance

- `cargo test`, `cargo fmt --check`, `pnpm test`, `pnpm lint`, `pnpm exec tsc --noEmit`, `pnpm build` all pass.
- No `PROGRESS.md` edit and no phase commit; the owner of the phase writes those.
- Report the one-line shape of the new debounce API.
