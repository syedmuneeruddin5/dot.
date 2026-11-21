# Progress

The current phase and the questions still waiting on the owner. Update both in the same commit as the phase.

## Phases

| Phase | Status | Commit | Note |
| --- | --- | --- | --- |
| 0 — Feasibility spike | done, signed off 2026-11-21 | `phase(0): feasibility spike` | throwaway code in `spike/`, report in `SPIKE-REPORT.md` |
| 1 — Foundation and shortcut window | done, signed off 2026-11-21 | `phase(1): foundation and the shortcut window` | app at the repo root, `spike/` deleted; opaque window, so the corners are square until Phase 7; config carries window, shortcut and logging only |
| 2 — Run modes and system integration | not started | — | |
| 3 — Design direction and visual shell | not started | — | creates `DESIGN.md` |
| 4 — Editing engine | not started | — | |
| 5 — Persistence and logical days | not started | — | |
| 6 — Undo, redo and move | not started | — | v0.1 milestone |
| 7 — Acrylic background | not started | — | |
| 8 — Priority and ordering | not started | — | one ordering implementation: priority groups, checked items sinking within their group |
| 9 — History | not started | — | |

## Phase 1 outcome

Verified on this machine: release build creates the config and log, `--debug` attaches to the console, the shortcut registers, the window lands at the computed spot on the mouse's monitor, `Esc` and focus loss hide, `Ctrl+Q` quits, a size/anchor change survives a restart, and a broken config falls back to defaults without being rewritten. The owner accepted the square card until Phase 7 and the TypeScript pin at `~6.0.3`. Placement on a second monitor stays unverified — this machine has one.

## Open questions

| Phase | Question | Status |
| --- | --- | --- |
| 0 | Numeric targets: hotkey-to-visible latency, idle RAM | answered: hybrid 108–109 MB idle, 43–61 ms to paint; warm 357.6 MB, 38–59 ms; cold 13.2 MB, 546–578 ms |
| 0 | Check-done binding | answered: `Ctrl+.`; `Alt+Space` is owned by another app on this machine |
| 0 | Window size and vertical anchor | answered: 560×420, centre at 42% of the work area; signed off |
| 2 | Default run mode | answered: `hybrid` (owner accepts hybrid and cold; hybrid paints like warm) |
| 3 | Visual direction: agent proposes 2–3, owner picks | open |
| 4 | `Backspace` at the start of a non-empty item merges it into the previous | open |
| 4 | Multi-line paste becomes multiple items | open |
| 4 | Caret on open goes to the end of the last item | open |
| 8 | Where an unchecked item returns to | open |
| 8 | Priority cycle order | open |
| 9 | Copy-to-today: checked state, and whether empty days appear | open |
