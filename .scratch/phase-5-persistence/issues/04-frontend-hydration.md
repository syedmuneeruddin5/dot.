# 04 — Frontend hydration and saving

Status: resolved
Type: task

Spec: `../spec.md` — sections "Bridge contract", "Frontend hydration", "Frontend validation", "Store", "User Stories" 1–12, 24. PRD §6.1.

## Scope

- `package.json`: add `zod`.
- New `src/bridge.ts`: Zod schema for `{ day: string, items: Item[] }` — non-empty items, `priority` integer `0..=3`, string ids/text, boolean done, string timestamps. Export a pure `parseDay(payload): Day | null` that logs loudly with `console.error` and returns null on a malformed payload. Export the `Day` type. Unit tests for a good payload and each rejection.
- `src/store.ts`: one action `loadDay(items: Item[])` that replaces `items` in order, keeping id, text, done, priority and timestamps. An empty array must never result: load one blank Item instead. Keep the "at least one Item" rule. Store tests for a loaded day and the empty-array case.
- `src/App.tsx`:
  - Hydrate on mount and on every `window-shown`: `invoke("get_today")` → `parseDay` → `loadDay`; on a null parse or a failed invoke, `console.error` and load the empty state (one blank Item) rather than rendering garbage.
  - Render rows only after the first answer arrives, so a warm window never paints the previous list. The card's existing 160 ms fade starts immediately.
  - After hydration, run `resetOnShow` so the caret rule uses the loaded list.
  - Save: subscribe once to the store and, when `items` changed by a real edit, `invoke("save_day", { items })` fire-and-forget with a swallowed rejection. Suppress the save that the hydration swap itself would trigger. Do not save on focus changes. Rust debounces, so send the whole list on every mutation.
  - Leave the hide, quit, keyboard, paste and scroll paths as they are.

## Acceptance

- `pnpm test`, `pnpm lint`, `pnpm exec tsc --noEmit`, `pnpm build` pass.
- No Rust change in this ticket.
- Hydration rejects a bad payload in the console, and the UI shows the empty state instead of crashing.

## Note

`window-shown` stays payload-free; it means "re-read the day". The day is never sent from the frontend.
