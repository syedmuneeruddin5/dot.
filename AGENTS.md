# dot.

A keyboard-first to-do window: a global hotkey opens a small dark list, `Esc` hides it, and nothing else is on screen. `docs/PRD.md` is the spec. This file is the working contract.

## Current phase

`docs/PROGRESS.md` holds the phase table and the open `[Confirm]` questions. Read it first, and update it in the same commit as the phase.

## Running the app

`pnpm tauri dev`, then the global hotkey. A standalone `pnpm dev` is not a preview:
it has no window and leaves an orphaned Vite on port 1420. To drive, screenshot or
stop the real window, see `docs/reference/driving-dot-on-windows.md`.

## Read before touching code

1. `docs/PRD.md` — the spec. §9 defines the phases.
2. `GLOSSARY.md` — the words. Use them in code, tests, issues and commits.
3. `docs/adr/` — decisions already made. Contradicting one is allowed, but say so out loud.
4. `DESIGN.md` — from Phase 3 on, the only source of colour, spacing, radius, type and motion values.
5. `SPIKE-REPORT.md` — from Phase 0 on, the numbers the defaults came from.
6. `docs/future/` — options already decided, deliberately not built yet.

## Docs stay true

A phase is not done while a doc it touched still contradicts it. The spec-like docs — this file, `docs/PRD.md`, `GLOSSARY.md`, `docs/adr/`, `DESIGN.md`, `SPIKE-REPORT.md` — change only with the owner's yes, asked once in the phase report; a typo fix is still an edit. `PROGRESS.md`, `docs/reference/` and `docs/future/` stay agent-written; only a doc that blocks the code interrupts a phase early.

Check at every phase report: a `[Confirm]` answered, an ADR contradicted, a `DESIGN.md` value changed, a path or command renamed.

## Phase gate

Build one phase, then stop and report: what was built, how to run it, what is unresolved, which `[Confirm]` items were hit, and which doc edits you propose. Wait for approval. Never start the next phase, and never leave the repo unrunnable.

One commit per phase:

```
phase(4): editing engine in memory

Why: the Notion-style feel is the product; nothing else matters until it feels right.
How: Zustand list state, one auto-growing textarea per item, custom caret and key handling, no persistence yet.
```

`Why:` and `How:` are required. Between checkpoints, `fix`, `docs`, `refactor` and `chore` commits are allowed; they do not replace the phase commit.

## Editing

- Edit the lines that change; rewrite only when most of the file changes. Change a construct in one edit, so the file never sits broken between calls.
- Read the file once, then anchor on the smallest text that is unique. A block you just wrote counts as read.
- Commit the preview before the owner edits it, adding only the preview files. Their changes then show as `git diff`.

## Non-negotiables

- Never lose an item. Atomic writes, flush on hide and exit, corrupt files renamed and survived.
- No network requests, ever.
- Keyboard first, no chrome: nothing on screen that isn't the list.
- Rust owns the system — window, shortcut, tray, config, storage, logical day, logging. React owns the screen — render, keyboard, motion, undo.
- Windows-specific code stays behind the `platform` module; core logic stays portable.
- pnpm only, never npm or yarn.
- Logging is verified on a release build with `--debug`, not only in dev. A release build is `pnpm tauri build`; a bare `cargo build --release` is still a dev build and loads `localhost:1420`.

## How to talk to me
- Use plain English, in the style of ASD-STE100 Simplified Technical English.
- Lead with the answer or result, then the reason.
- Use clear headings.
- Use everyday words. No metaphors, buzzwords or made-up labels. Keep real technical names (files, functions, errors) exact.
- Assume I have not followed your work. Explain a term the first time you use it.

## Motion

Every animation uses Motion. Values come from `DESIGN.md`, never from a component. Craft follows the `emil-design-eng` skill. Motion stays quick and purposeful, and never blocks typing or delays a hide.

## Testing

Test what would silently lose an item or mis-date a day: day arithmetic, storage, undo, ordering. Nothing else.

A pre-commit hook runs `pnpm lint`, `pnpm exec tsc --noEmit` and `cargo fmt --check`. Enable it once per clone: `git config core.hooksPath .githooks`.

## Subagents

Context is the scarce resource: delegate what would otherwise spend the main thread on reading, searching or trawling logs — research into an external API or library, a search across many files, a bug whose cause is not yet obvious, a test or build run, an independent review of a finished phase. What needs the contract's judgement stays here: decisions, `[Confirm]` items, the phase report and the commit. A fix you can make without reading past the open file stays put too.

A subagent starts with nothing, so name the constraints that bind it. It returns a short report — the conclusion, `file:line` where it matters, no file contents, no transcript — and writes anything durable to a file, so the main thread holds a pointer and does not re-read what the subagent already read. It may edit only inside the scope you name, never commits, and never speaks to the owner. Dispatch independent work together.

## Reference

External API detail used more than once — a library, framework, language or rule — goes in `docs/reference/<topic>.md` with its source and version, so it is looked up once instead of remembered. Building knowledge only; behaviour stays in the PRD.

## Agent skills

### Issue tracker

Issues and specs are markdown files under `.scratch/<feature-slug>/` in this repo. See `docs/agents/issue-tracker.md`.

### Triage labels

The five canonical triage roles use their default strings (`needs-triage`, `needs-info`, `ready-for-agent`, `ready-for-human`, `wontfix`). See `docs/agents/triage-labels.md`.

### Domain docs

Single-context: one `GLOSSARY.md` and `docs/adr/` at the repo root. See `docs/agents/domain.md`.
