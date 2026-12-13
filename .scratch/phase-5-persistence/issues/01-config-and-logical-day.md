# 01 — Config keys, logical day and days path

Status: resolved
Type: task

Spec: `../spec.md` — sections "Config", "Day arithmetic", "Dev data", "Logging".

## Scope

- `src-tauri/src/config.rs`: add to `Behavior`
  - `day_start_hour: i64`, default `4`; values outside `0..=23` fall back to the default with a note.
  - `history_retention_days: i64`, default `30`; values below `1` fall back to the default with a note.
  Follow the existing `hybrid_idle_destroy_minutes` pattern (i64 field, `validate` fallback, test).
- `src-tauri/config.default.toml`: the two keys under `[behavior]` with one-line comments, matching the shipped file's style. The default file must still equal `Config::default()` (existing test).
- `src-tauri/Cargo.toml`: add `chrono = "0.4"` (already in `Cargo.lock` at 0.4.45).
- New `src-tauri/src/day.rs`:
  - `pub fn logical_day(now: chrono::NaiveDateTime, start_hour: i64) -> chrono::NaiveDate` — subtract `start_hour` from the wall clock, take the date. No timezone offsets.
  - `pub fn today(start_hour: i64) -> NaiveDate` using `chrono::Local::now().naive_local()`.
  - Unit tests: 03:59 and 04:00 with hour 4; 23:59 and 00:00; month end; year end; a spring-forward wall-clock gap; an autumn overlap; hours `0` and `23`; a mid-day hour change producing the previous date. Fixed datetimes, never the machine clock (except `today`).
- `src-tauri/src/paths.rs`: `pub fn days_dir() -> PathBuf` — dev build: repo root `days` (same `CARGO_MANIFEST_DIR` trick as `config_file`); release: `app_dir().join("days")`.
- `.gitignore`: add `/days/`.
- `src-tauri/src/lib.rs`: add `mod day;` only. Do not touch the lifecycle.

## Acceptance

- `cargo test` passes, including the existing config tests.
- `cargo fmt --check` passes.
- No behaviour beyond the above; storage and commands belong to later tickets.

## Notes

- Do not create the `days` directory in this ticket.
- `NaiveDateTime` arithmetic across DST is intentional: wall clock minus an hour is the definition in the spec.
