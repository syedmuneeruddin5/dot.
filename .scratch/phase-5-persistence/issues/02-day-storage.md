# 02 — Day storage module

Status: resolved
Type: task
Blocked by: 01

Spec: `../spec.md` — sections "Day file", "Storage module", "Corrupt handling", "Prune", "Empty-day rule", "Testing Decisions". PRD §6.6 for the file shape.

## Scope

New `src-tauri/src/storage.rs`, one module that owns the days directory and every file operation. The directory is injected so tests use a scratch folder.

- `Item` (serde, camelCase): `id: String`, `text: String`, `done: bool`, `priority` 0–3, `createdAt`/`updatedAt` as strings that must parse as RFC 3339. Timestamps are stored as strings so a round trip is byte-identical. Confirm `priority` range on load.
- `Day` (serde): `schemaVersion: u32` must be `1`; `day: String` must equal the file's date; `items: Vec<Item>` must be non-empty. Unknown extra fields are ignored.
- `Storage { dir: PathBuf }` with `Storage::new(dir)`:
  - `load(&self, day: NaiveDate) -> Vec<Item>` — missing file = empty; a valid file = its items; anything else is corrupt: rename to `<name>.json.corrupt-<unix seconds>`, log the reason with `log::warn!`, return empty. Never delete.
  - `save(&self, day: NaiveDate, items: &[Item]) -> std::io::Result<()>` — if no item has non-whitespace text, remove any existing day file and write nothing; otherwise serialize and write `<day>.json.tmp` beside the target, then rename over `<day>.json`. Leave a `shortcut:` comment at the write: no `fsync`, so a power cut can lose the newest write while an app kill cannot.
  - `prune(&self, today: NaiveDate, keep: usize) -> usize` — keep today plus the newest `keep - 1` day files before it; delete only names that parse as dates; never prune `.corrupt-*` or future-dated files; return the number deleted.
- `src-tauri/src/lib.rs`: add `mod storage;` only. Do not wire commands or lifecycle.
- `src-tauri/Cargo.toml`: add `serde_json = "1"` and `[dev-dependencies] tempfile = "3"` (both already in `Cargo.lock`).

## Tests (through the public seam only)

Round trip every Item field including `\n` soft breaks and priority; array order; timestamps unchanged; no `.tmp` left after a save; a failed write leaves the previous file readable (block the temp path with a directory); a corrupt file is renamed, its bytes still on disk, and `load` returns empty; a mismatched `day` is corrupt; an empty `items` array is corrupt; unknown `schemaVersion` is corrupt; bad JSON is corrupt; prune keeps 30 and deletes older; prune ignores `.corrupt-*` and future dates; saving a textless day removes its file; saving a day with text replaces the file.

Use `tempfile::tempdir()` for each test. Assert external behaviour, not counters or log text (the prune count is the one allowed return value).

## Acceptance

- `cargo test`, `cargo fmt --check` pass.
- No Tauri command, lifecycle or React change in the diff.
