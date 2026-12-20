use crate::storage::{Item, Storage};
use chrono::NaiveDate;
use std::sync::Mutex;

/// The loaded day and the newest snapshot of its Items. Rust is the authority the frontend
/// reloads from and the only writer (ADR 0004).
pub struct LiveList {
    state: Mutex<State>,
}

struct State {
    day: NaiveDate,
    items: Vec<Item>,
    dirty: bool,
    /// Bumped by every snapshot and every successful write, so a pending save can go stale.
    generation: u64,
    /// The generation the one debounce timer is waiting on; `None` when no timer is alive.
    timer: Option<u64>,
}

impl LiveList {
    /// A day that was just loaded is clean: nothing has changed since it came off disk.
    pub fn new(day: NaiveDate, items: Vec<Item>) -> Self {
        Self {
            state: Mutex::new(State {
                day,
                items,
                dirty: false,
                generation: 0,
                timer: None,
            }),
        }
    }

    /// The loaded day and its Items. Reading never swaps days.
    pub fn get(&self) -> (NaiveDate, Vec<Item>) {
        let state = crate::lock(&self.state);
        (state.day, state.items.clone())
    }

    /// Replaces the snapshot and marks the day dirty. Returns true when this save must start
    /// the debounce timer; false means a live timer already covers it and will pick it up.
    pub fn snapshot(&self, items: Vec<Item>) -> bool {
        let mut state = crate::lock(&self.state);
        state.items = items;
        state.dirty = true;
        state.generation += 1;
        if state.timer.is_some() {
            return false;
        }
        state.timer = Some(state.generation);
        true
    }

    /// Writes the snapshot now, skipping the debounce. A clean day writes nothing.
    pub fn flush(&self, storage: &Storage) {
        write(&mut crate::lock(&self.state), storage);
    }

    /// One tick of the debounce timer. It writes when no newer snapshot arrived, and returns
    /// true so the timer ends; false means a newer snapshot did or the write failed, so it waits
    /// again.
    pub fn write_if_current(&self, storage: &Storage) -> bool {
        let mut state = crate::lock(&self.state);
        let Some(started) = state.timer else {
            return true;
        };
        if state.generation != started {
            state.timer = Some(state.generation);
            return false;
        }
        write(&mut state, storage);
        if state.dirty {
            // A failed write keeps the timer alive so the next tick retries it.
            return false;
        }
        state.timer = None;
        true
    }

    /// Swaps in `today` when it differs from the loaded day, returning the day that was left.
    /// The old day is flushed under its own key before its Items are replaced.
    pub fn rollover(&self, storage: &Storage, today: NaiveDate) -> Option<NaiveDate> {
        let mut state = crate::lock(&self.state);
        if state.day == today {
            return None;
        }
        write(&mut state, storage);
        // A day that would not write stays live, so the next hide, quit or show retries it.
        if state.dirty {
            return None;
        }
        let old = state.day;
        state.day = today;
        state.items = storage.load(today);
        state.dirty = false;
        // A debounce for the old day must not write it again.
        state.generation += 1;
        Some(old)
    }
}

/// Writes a dirty day; the flag clears only when the write succeeded, so a failure is retried.
fn write(state: &mut State, storage: &Storage) {
    if !state.dirty {
        return;
    }
    match storage.save(state.day, &state.items) {
        Ok(()) => {
            state.dirty = false;
            // A pending debounce is now stale, so it cannot write this day again.
            state.generation += 1;
            log::debug!("saved day={} items={}", state.day, state.items.len());
        }
        Err(err) => log::error!("could not save day={}: {err}", state.day),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const AT: &str = "2026-12-13T09:00:00Z";

    fn day(text: &str) -> NaiveDate {
        NaiveDate::parse_from_str(text, "%Y-%m-%d").expect("the test date is valid")
    }

    fn item(text: &str) -> Item {
        Item {
            id: "a".into(),
            text: text.into(),
            done: false,
            priority: 0,
            created_at: AT.into(),
            updated_at: AT.into(),
        }
    }

    fn scratch() -> (tempfile::TempDir, Storage) {
        let dir = tempfile::tempdir().expect("a scratch directory");
        let storage = Storage::new(dir.path().to_path_buf());
        (dir, storage)
    }

    #[test]
    fn a_loaded_day_reports_its_day_and_items() {
        let items = vec![item("buy milk")];

        let live = LiveList::new(day("2026-12-13"), items.clone());

        assert_eq!(live.get(), (day("2026-12-13"), items));
    }

    #[test]
    fn a_flush_writes_the_snapshot_to_its_day_file() {
        let (_, storage) = scratch();
        let live = LiveList::new(day("2026-12-13"), Vec::new());
        let items = vec![item("buy milk")];

        live.snapshot(items.clone());
        live.flush(&storage);

        assert_eq!(storage.load(day("2026-12-13")), items);
    }

    #[test]
    fn a_flush_with_nothing_new_writes_nothing() {
        let (dir, storage) = scratch();
        let live = LiveList::new(day("2026-12-13"), Vec::new());
        live.snapshot(vec![item("buy milk")]);
        live.flush(&storage);
        std::fs::remove_file(dir.path().join("2026-12-13.json")).expect("the day file is removed");

        live.flush(&storage);

        assert!(!dir.path().join("2026-12-13.json").exists());
    }

    #[test]
    fn only_the_first_snapshot_starts_the_timer() {
        let live = LiveList::new(day("2026-12-13"), Vec::new());

        assert!(live.snapshot(vec![item("first")]), "the idle timer starts");
        assert!(
            !live.snapshot(vec![item("newer")]),
            "a live timer covers it"
        );
    }

    #[test]
    fn a_save_replaced_by_a_newer_one_writes_nothing() {
        let (dir, storage) = scratch();
        let live = LiveList::new(day("2026-12-13"), Vec::new());
        live.snapshot(vec![item("old")]);
        live.snapshot(vec![item("new")]);

        assert!(
            !live.write_if_current(&storage),
            "a newer snapshot restarts the wait"
        );

        assert!(!dir.path().join("2026-12-13.json").exists());

        assert!(live.write_if_current(&storage), "the timer is done");

        assert_eq!(
            storage.load(day("2026-12-13")),
            vec![item("new")],
            "the newest snapshot is what lands"
        );
    }

    #[test]
    fn a_failed_save_is_written_by_the_next_flush() {
        let (dir, storage) = scratch();
        let live = LiveList::new(day("2026-12-13"), Vec::new());
        let blocked = dir.path().join("2026-12-13.json.tmp");
        std::fs::create_dir(&blocked).expect("the temp path is blocked by a directory");
        live.snapshot(vec![item("buy milk")]);

        live.flush(&storage);

        assert!(!dir.path().join("2026-12-13.json").exists());

        std::fs::remove_dir(&blocked).expect("the block is removed");
        live.flush(&storage);

        assert_eq!(storage.load(day("2026-12-13")), vec![item("buy milk")]);
    }

    #[test]
    fn a_failed_debounced_save_is_retried_by_the_next_tick() {
        let (dir, storage) = scratch();
        let live = LiveList::new(day("2026-12-13"), Vec::new());
        let blocked = dir.path().join("2026-12-13.json.tmp");
        std::fs::create_dir(&blocked).expect("the temp path is blocked by a directory");
        live.snapshot(vec![item("buy milk")]);

        assert!(
            !live.write_if_current(&storage),
            "the failed tick keeps waiting"
        );
        assert!(!dir.path().join("2026-12-13.json").exists());

        std::fs::remove_dir(&blocked).expect("the block is removed");
        assert!(
            live.write_if_current(&storage),
            "the retry finishes the timer"
        );
        assert_eq!(storage.load(day("2026-12-13")), vec![item("buy milk")]);
    }

    #[test]
    fn a_rollover_writes_the_old_day_and_loads_the_new_one() {
        let (_, storage) = scratch();
        storage
            .save(day("2026-12-14"), &[item("a fresh day")])
            .expect("the new day is seeded");
        let live = LiveList::new(day("2026-12-13"), Vec::new());
        live.snapshot(vec![item("yesterday")]);

        let swapped = live.rollover(&storage, day("2026-12-14"));

        assert_eq!(swapped, Some(day("2026-12-13")));
        assert_eq!(
            storage.load(day("2026-12-13")),
            vec![item("yesterday")],
            "the old day is written under its own key"
        );
        assert_eq!(live.get(), (day("2026-12-14"), vec![item("a fresh day")]));
    }

    #[test]
    fn a_rollover_whose_save_fails_keeps_the_old_day() {
        let (dir, storage) = scratch();
        let live = LiveList::new(day("2026-12-13"), Vec::new());
        let blocked = dir.path().join("2026-12-13.json.tmp");
        std::fs::create_dir(&blocked).expect("the temp path is blocked by a directory");
        live.snapshot(vec![item("yesterday")]);

        assert_eq!(live.rollover(&storage, day("2026-12-14")), None);

        assert_eq!(live.get(), (day("2026-12-13"), vec![item("yesterday")]));
    }

    #[test]
    fn a_rollover_to_the_same_day_keeps_the_live_list() {
        let (_, storage) = scratch();
        storage
            .save(day("2026-12-13"), &[item("on disk")])
            .expect("the day is seeded");
        let live = LiveList::new(day("2026-12-13"), Vec::new());
        live.snapshot(vec![item("in memory")]);

        assert_eq!(live.rollover(&storage, day("2026-12-13")), None);

        assert_eq!(live.get(), (day("2026-12-13"), vec![item("in memory")]));
    }
}
