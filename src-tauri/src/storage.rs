use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::Mutex;

/// One row of the list. Timestamps stay strings so a round trip is byte-identical.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Item {
    pub id: String,
    pub text: String,
    pub done: bool,
    pub priority: u8,
    pub created_at: String,
    pub updated_at: String,
}

/// The file shape from PRD §6.6. Unknown extra fields are ignored.
#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Day {
    schema_version: u32,
    day: String,
    items: Vec<Item>,
}

/// Owns the days directory: one `<day>.json` per logical day.
pub struct Storage {
    dir: PathBuf,
    /// Days whose file could not be read and could not be moved aside. A save would destroy
    /// the only copy, so this run never writes over them.
    blocked: Mutex<HashSet<NaiveDate>>,
}

impl Storage {
    pub fn new(dir: PathBuf) -> Self {
        Self {
            dir,
            blocked: Mutex::new(HashSet::new()),
        }
    }

    fn file(&self, day: NaiveDate) -> PathBuf {
        self.dir.join(format!("{day}.json"))
    }

    pub fn load(&self, day: NaiveDate) -> Vec<Item> {
        let path = self.file(day);
        let text = match std::fs::read_to_string(&path) {
            Ok(text) => text,
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => return Vec::new(),
            Err(err) => {
                log::warn!("could not read {}: {err}", path.display());
                self.set_aside(day, &path);
                return Vec::new();
            }
        };
        match parse(&text, day) {
            Ok(items) => items,
            Err(reason) => {
                log::warn!("{} is corrupt ({reason}); opening empty", path.display());
                self.set_aside(day, &path);
                Vec::new()
            }
        }
    }

    /// Never delete: the bytes may be the only copy of the list. When they cannot be moved
    /// aside either, the day is blocked so a save cannot overwrite them.
    fn set_aside(&self, day: NaiveDate, path: &std::path::Path) {
        let aside = self.dir.join(format!(
            "{day}.json.corrupt-{}",
            Utc::now().timestamp_millis()
        ));
        if let Err(err) = std::fs::rename(path, &aside) {
            log::error!(
                "could not move {} aside: {err}; this day will not be saved over",
                path.display()
            );
            crate::lock(&self.blocked).insert(day);
        }
    }

    pub fn save(&self, day: NaiveDate, items: &[Item]) -> std::io::Result<()> {
        let path = self.file(day);
        if crate::lock(&self.blocked).contains(&day) {
            return Err(std::io::Error::other(format!(
                "{day} could not be read, so it is not saved over"
            )));
        }
        // A file that would not load back is worse than a failed save.
        if let Some(reason) = items.iter().find_map(item_error) {
            return Err(std::io::Error::other(reason));
        }
        if !items.iter().any(|item| !item.text.trim().is_empty()) {
            return match std::fs::remove_file(&path) {
                Err(err) if err.kind() != std::io::ErrorKind::NotFound => Err(err),
                _ => Ok(()),
            };
        }
        let json = serde_json::to_vec_pretty(&Day {
            schema_version: 1,
            day: day.to_string(),
            items: items.to_vec(),
        })
        .map_err(std::io::Error::other)?;
        std::fs::create_dir_all(&self.dir)?;
        let tmp = self.dir.join(format!("{day}.json.tmp"));
        // shortcut: no fsync, so an app kill cannot lose a save but a power cut can.
        std::fs::write(&tmp, json)?;
        std::fs::rename(&tmp, path)
    }

    /// Keeps today plus the newest `keep - 1` days before it. Files that do not parse as
    /// a date, `.corrupt-*` files and future days are never touched.
    pub fn prune(&self, today: NaiveDate, keep: usize) -> usize {
        let Ok(entries) = std::fs::read_dir(&self.dir) else {
            return 0;
        };
        let mut past: Vec<NaiveDate> = entries
            .flatten()
            .filter_map(|entry| {
                let path = entry.path();
                if path.extension()? != "json" {
                    return None;
                }
                let date =
                    NaiveDate::parse_from_str(path.file_stem()?.to_str()?, "%Y-%m-%d").ok()?;
                (date < today).then_some(date)
            })
            .collect();
        past.sort_unstable_by(|a, b| b.cmp(a));

        let mut deleted = 0;
        for date in past.into_iter().skip(keep.saturating_sub(1)) {
            match std::fs::remove_file(self.file(date)) {
                Ok(()) => deleted += 1,
                Err(err) => log::warn!("could not prune {}: {err}", self.file(date).display()),
            }
        }
        deleted
    }
}

/// The per-Item rules shared by `parse` and `save`, so a save can never write a file that
/// `load` would reject as corrupt.
fn item_error(item: &Item) -> Option<String> {
    if item.priority > 3 {
        return Some(format!("priority {} is not 0..3", item.priority));
    }
    for stamp in [&item.created_at, &item.updated_at] {
        if DateTime::parse_from_rfc3339(stamp).is_err() {
            return Some(format!("{stamp:?} is not an RFC 3339 timestamp"));
        }
    }
    None
}

fn parse(text: &str, day: NaiveDate) -> Result<Vec<Item>, String> {
    let file: Day = serde_json::from_str(text).map_err(|err| err.to_string())?;
    if file.schema_version != 1 {
        return Err(format!("schemaVersion {} is not 1", file.schema_version));
    }
    if file.day != day.to_string() {
        return Err(format!("day {:?} is not {day}", file.day));
    }
    if file.items.is_empty() {
        return Err("items is empty".into());
    }
    if let Some(reason) = file.items.iter().find_map(item_error) {
        return Err(reason);
    }
    Ok(file.items)
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Duration;

    const AT: &str = "2026-12-13T09:00:00Z";

    fn day(text: &str) -> NaiveDate {
        NaiveDate::parse_from_str(text, "%Y-%m-%d").expect("the test date is valid")
    }

    fn item(id: &str, text: &str) -> Item {
        Item {
            id: id.into(),
            text: text.into(),
            done: false,
            priority: 0,
            created_at: AT.into(),
            updated_at: AT.into(),
        }
    }

    #[test]
    fn a_saved_day_loads_back_every_field_in_order() {
        let dir = tempfile::tempdir().expect("a scratch directory");
        let storage = Storage::new(dir.path().to_path_buf());

        let mut first = item("a", "milk\nand eggs");
        first.done = true;
        first.priority = 2;
        first.created_at = "2026-12-13T09:00:00.123+02:00".into();
        first.updated_at = "2026-12-13T10:30:00Z".into();
        let mut second = item("b", "call the plumber");
        second.priority = 1;
        let mut third = item("c", "ship the release");
        third.priority = 3;
        let items = vec![first, second, third];

        storage
            .save(day("2026-12-13"), &items)
            .expect("the day saves");

        assert_eq!(storage.load(day("2026-12-13")), items);
        assert!(!dir.path().join("2026-12-13.json.tmp").exists());
    }

    /// Writes `json` as the day's file, then asserts it is treated as corrupt.
    fn assert_corrupt(json: &str) {
        let dir = tempfile::tempdir().expect("a scratch directory");
        let path = dir.path().join("2026-12-13.json");
        std::fs::write(&path, json).expect("the corrupt file is written");

        let loaded = Storage::new(dir.path().to_path_buf()).load(day("2026-12-13"));

        assert!(loaded.is_empty());
        assert!(!path.exists());
        let renamed: Vec<String> = std::fs::read_dir(dir.path())
            .expect("the directory reads")
            .map(|entry| {
                entry
                    .expect("an entry")
                    .file_name()
                    .to_string_lossy()
                    .into_owned()
            })
            .filter(|name| name.contains(".json.corrupt-"))
            .collect();
        assert_eq!(renamed.len(), 1);
        assert_eq!(
            std::fs::read_to_string(dir.path().join(&renamed[0]))
                .expect("the corrupt bytes remain"),
            json
        );
    }

    #[test]
    fn bad_json_is_renamed_aside_and_the_day_opens_empty() {
        assert_corrupt("not json");
    }

    #[test]
    fn a_mismatched_day_field_is_corrupt() {
        assert_corrupt(
            r#"{"schemaVersion":1,"day":"2026-12-12","items":[{"id":"a","text":"x","done":false,"priority":0,"createdAt":"2026-12-13T09:00:00Z","updatedAt":"2026-12-13T09:00:00Z"}]}"#,
        );
    }

    #[test]
    fn an_unreadable_day_path_is_renamed_aside_and_the_day_opens_empty() {
        let dir = tempfile::tempdir().expect("a scratch directory");
        let path = dir.path().join("2026-12-13.json");
        std::fs::create_dir(&path).expect("the day path is blocked by a directory");

        let loaded = Storage::new(dir.path().to_path_buf()).load(day("2026-12-13"));

        assert!(loaded.is_empty());
        assert!(!path.exists());
    }

    #[test]
    fn an_empty_items_array_is_corrupt() {
        assert_corrupt(r#"{"schemaVersion":1,"day":"2026-12-13","items":[]}"#);
    }

    #[test]
    fn an_unknown_schema_version_is_corrupt() {
        assert_corrupt(
            r#"{"schemaVersion":2,"day":"2026-12-13","items":[{"id":"a","text":"x","done":false,"priority":0,"createdAt":"2026-12-13T09:00:00Z","updatedAt":"2026-12-13T09:00:00Z"}]}"#,
        );
    }

    #[test]
    fn a_priority_out_of_range_is_corrupt() {
        assert_corrupt(
            r#"{"schemaVersion":1,"day":"2026-12-13","items":[{"id":"a","text":"x","done":false,"priority":4,"createdAt":"2026-12-13T09:00:00Z","updatedAt":"2026-12-13T09:00:00Z"}]}"#,
        );
    }

    #[test]
    fn a_timestamp_that_is_not_rfc3339_is_corrupt() {
        assert_corrupt(
            r#"{"schemaVersion":1,"day":"2026-12-13","items":[{"id":"a","text":"x","done":false,"priority":0,"createdAt":"yesterday","updatedAt":"2026-12-13T09:00:00Z"}]}"#,
        );
    }

    #[test]
    fn saving_a_day_with_no_text_writes_nothing_and_removes_its_file() {
        let dir = tempfile::tempdir().expect("a scratch directory");
        let storage = Storage::new(dir.path().to_path_buf());
        let path = dir.path().join("2026-12-13.json");

        storage
            .save(day("2026-12-13"), &[item("a", "buy milk")])
            .expect("the day saves");
        assert!(path.exists());

        let mut pressed = item("b", "");
        pressed.done = true;
        storage
            .save(day("2026-12-13"), &[item("a", "   "), pressed])
            .expect("a textless day is not an error");

        assert!(!path.exists());
        assert!(storage.load(day("2026-12-13")).is_empty());
    }

    #[test]
    fn saving_text_over_a_day_replaces_its_items() {
        let dir = tempfile::tempdir().expect("a scratch directory");
        let storage = Storage::new(dir.path().to_path_buf());

        storage
            .save(day("2026-12-13"), &[item("a", "old")])
            .expect("the first save works");
        storage
            .save(day("2026-12-13"), &[item("b", "new"), item("c", "newer")])
            .expect("the second save works");

        assert_eq!(
            storage.load(day("2026-12-13")),
            vec![item("b", "new"), item("c", "newer")]
        );
        assert!(!dir.path().join("2026-12-13.json.tmp").exists());
    }

    #[test]
    fn a_failed_write_keeps_the_previous_file_readable() {
        let dir = tempfile::tempdir().expect("a scratch directory");
        let storage = Storage::new(dir.path().to_path_buf());
        let original = vec![item("a", "kept")];
        storage
            .save(day("2026-12-13"), &original)
            .expect("the first save works");
        std::fs::create_dir(dir.path().join("2026-12-13.json.tmp"))
            .expect("the temp path is blocked by a directory");

        assert!(
            storage
                .save(day("2026-12-13"), &[item("b", "lost")])
                .is_err()
        );
        assert_eq!(storage.load(day("2026-12-13")), original);
    }

    #[test]
    fn an_item_that_would_not_load_back_is_not_written() {
        let dir = tempfile::tempdir().expect("a scratch directory");
        let storage = Storage::new(dir.path().to_path_buf());
        let mut bad = item("a", "x");
        bad.priority = 4;

        assert!(storage.save(day("2026-12-13"), &[bad]).is_err());

        assert!(!dir.path().join("2026-12-13.json").exists());
    }

    #[test]
    fn a_day_that_could_not_be_moved_aside_is_never_saved_over() {
        let dir = tempfile::tempdir().expect("a scratch directory");
        let storage = Storage::new(dir.path().to_path_buf());
        let day = day("2026-12-13");
        // What a failed rename leaves behind: the bytes are still at the day path.
        crate::lock(&storage.blocked).insert(day);

        assert!(storage.save(day, &[item("a", "new")]).is_err());

        assert!(!dir.path().join("2026-12-13.json").exists());
    }

    fn touch(dir: &std::path::Path, name: &str) {
        std::fs::write(dir.join(name), "{}").expect("the test file is written");
    }

    #[test]
    fn prune_keeps_today_and_the_twenty_nine_days_before_it() {
        let dir = tempfile::tempdir().expect("a scratch directory");
        let storage = Storage::new(dir.path().to_path_buf());
        let today = day("2026-12-13");
        for ago in 0..40 {
            touch(dir.path(), &format!("{}.json", today - Duration::days(ago)));
        }

        assert_eq!(storage.prune(today, 30), 10);

        for ago in 0..30 {
            assert!(
                dir.path()
                    .join(format!("{}.json", today - Duration::days(ago)))
                    .exists()
            );
        }
        for ago in 30..40 {
            assert!(
                !dir.path()
                    .join(format!("{}.json", today - Duration::days(ago)))
                    .exists()
            );
        }
    }

    #[test]
    fn prune_never_touches_corrupt_files_or_future_days() {
        let dir = tempfile::tempdir().expect("a scratch directory");
        let storage = Storage::new(dir.path().to_path_buf());
        let today = day("2026-12-13");
        touch(dir.path(), "2026-12-12.json");
        touch(dir.path(), "2026-12-11.json");
        touch(dir.path(), "2026-12-10.json");
        touch(dir.path(), "2026-12-13.json.corrupt-1765627200");
        touch(dir.path(), "2026-12-20.json");

        assert_eq!(storage.prune(today, 2), 2);

        assert!(dir.path().join("2026-12-12.json").exists());
        assert!(!dir.path().join("2026-12-11.json").exists());
        assert!(!dir.path().join("2026-12-10.json").exists());
        assert!(
            dir.path()
                .join("2026-12-13.json.corrupt-1765627200")
                .exists()
        );
        assert!(dir.path().join("2026-12-20.json").exists());
    }
}
