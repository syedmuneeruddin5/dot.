# dot.

A keyboard-first to-do window: a global hotkey opens a small dark list, `Esc` hides it, and nothing else is on screen. `docs/PRD.md` is the spec. This file is the working contract.

## Current phase

`docs/PROGRESS.md` holds the phase table and the open `[Confirm]` questions. Read it first, and update it in the same commit as the phase.

## Read before touching code

1. `docs/PRD.md` — the spec. §9 defines the phases.
2. `GLOSSARY.md` — the words. Use them in code, tests, issues and commits.
3. `docs/adr/` — decisions already made. Contradicting one is allowed, but say so out loud.
4. `DESIGN.md` — from Phase 3 on, the only source of colour, spacing, radius, type and motion values.
5. `SPIKE-REPORT.md` — from Phase 0 on, the numbers the defaults came from.

## Phase gate

Build one phase, then stop and report: what was built, how to run it, what is unresolved, which `[Confirm]` items were hit. Wait for approval. Never start the next phase, and never leave the repo unrunnable.

One commit per phase:

```
phase(4): editing engine in memory

Why: the Notion-style feel is the product; nothing else matters until it feels right.
How: Zustand list state, one auto-growing textarea per item, custom caret and key handling, no persistence yet.
```

`Why:` and `How:` are required. Between checkpoints, `fix`, `docs`, `refactor` and `chore` commits are allowed; they do not replace the phase commit.

## Non-negotiables

- Never lose an item. Atomic writes, flush on hide and exit, corrupt files renamed and survived.
- No network requests, ever. No background timers or polling.
- Keyboard first, no chrome: nothing on screen that isn't the list.
- Rust owns the system — window, shortcut, tray, config, storage, logical day, logging. React owns the screen — render, keyboard, motion, undo.
- Windows-specific code stays behind the `platform` module; core logic stays portable.
- pnpm only, never npm or yarn.
- Logging is verified on a release build with `--debug`, not only in dev. A release build is `pnpm tauri build`; a bare `cargo build --release` is still a dev build and loads `localhost:1420`.

## Motion

Every animation uses Motion. Values come from `DESIGN.md`, never from a component. Craft follows the `emil-design-eng` skill. Motion stays quick and purposeful, and never blocks typing or delays a hide.

## Ask before

1. Adding a dependency.
2. Changing the day-file schema, name or location.
3. Adding a colour, spacing, radius or motion value that `DESIGN.md` doesn't have.
4. Doing work from a later phase.
5. Deciding a `[Confirm]` item.

## Testing

Test what would silently lose an item or mis-date a day: day arithmetic, storage, undo, ordering. Nothing else.

A pre-commit hook runs `pnpm lint` and `cargo fmt --check`. Enable it once per clone: `git config core.hooksPath .githooks`.

## Reference

External API detail used more than once — a library, framework, language or rule — goes in `docs/reference/<topic>.md` with its source and version, so it is looked up once instead of remembered. Building knowledge only; behaviour stays in the PRD.

## Agent skills

### Issue tracker

Issues and specs are markdown files under `.scratch/<feature-slug>/` in this repo. See `docs/agents/issue-tracker.md`.

### Triage labels

The five canonical triage roles use their default strings (`needs-triage`, `needs-info`, `ready-for-agent`, `ready-for-human`, `wontfix`). See `docs/agents/triage-labels.md`.

### Domain docs

Single-context: one `GLOSSARY.md` and `docs/adr/` at the repo root. See `docs/agents/domain.md`.
