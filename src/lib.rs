use std::{
    collections::BTreeSet,
    fs::File,
    io::{self, ErrorKind, Write},
    path::{Path, PathBuf},
    sync::Mutex,
};

use serde::{Deserialize, Serialize};
use tempfile::NamedTempFile;
use time::Date;

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct HabitData {
    version: u8,
    exercise: BTreeSet<Date>,
}

impl Default for HabitData {
    fn default() -> Self {
        Self {
            version: 1,
            exercise: BTreeSet::new(),
        }
    }
}

pub struct HabitStore {
    path: PathBuf,
    lock: Mutex<()>,
}

impl HabitStore {
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self {
            path: path.into(),
            lock: Mutex::new(()),
        }
    }

    pub fn exercise_days(&self) -> io::Result<BTreeSet<Date>> {
        let _guard = self
            .lock
            .lock()
            .map_err(|_| io::Error::other("store lock poisoned"))?;
        Ok(self.read()?.exercise)
    }

    pub fn set_exercised(&self, date: Date, exercised: bool) -> io::Result<()> {
        let _guard = self
            .lock
            .lock()
            .map_err(|_| io::Error::other("store lock poisoned"))?;
        let mut stored = self.read()?;
        if exercised {
            stored.exercise.insert(date);
        } else {
            stored.exercise.remove(&date);
        }
        self.write(&stored)
    }

    fn read(&self) -> io::Result<HabitData> {
        let file = match File::open(&self.path) {
            Ok(file) => file,
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(HabitData::default()),
            Err(error) => return Err(error),
        };
        let data: HabitData = serde_json::from_reader(file)?;
        if data.version != 1 {
            return Err(io::Error::new(
                ErrorKind::InvalidData,
                "unsupported data version",
            ));
        }
        Ok(data)
    }

    fn write(&self, data: &HabitData) -> io::Result<()> {
        let parent = self
            .path
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or_else(|| Path::new("."));
        let mut file = NamedTempFile::new_in(parent)?;
        serde_json::to_writer_pretty(&mut file, data)?;
        writeln!(file)?;
        file.as_file().sync_all()?;
        file.persist(&self.path).map_err(|error| error.error)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{fs, sync::Arc, thread};

    fn date(day: u8) -> Date {
        Date::from_calendar_date(2027, time::Month::January, day).unwrap()
    }

    #[test]
    fn saves_deduplicates_and_removes_days() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("habits.json");
        let store = HabitStore::new(&path);
        assert!(store.exercise_days().unwrap().is_empty());
        store.set_exercised(date(1), true).unwrap();
        store.set_exercised(date(1), true).unwrap();
        store.set_exercised(date(2), true).unwrap();
        assert_eq!(
            HabitStore::new(&path).exercise_days().unwrap(),
            BTreeSet::from([date(1), date(2)])
        );
        store.set_exercised(date(1), false).unwrap();
        assert_eq!(store.exercise_days().unwrap(), BTreeSet::from([date(2)]));
    }

    #[test]
    fn refuses_to_overwrite_invalid_or_unknown_data() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("habits.json");
        let store = HabitStore::new(&path);
        for input in [
            "not json",
            r#"{"version":2,"exercise":[]}"#,
            r#"{"version":1,"exercise":[],"other":[]}"#,
        ] {
            fs::write(&path, input).unwrap();
            assert!(store.set_exercised(date(1), true).is_err());
            assert_eq!(fs::read_to_string(&path).unwrap(), input);
        }
    }

    #[test]
    fn serializes_concurrent_updates_on_one_store() {
        let dir = tempfile::tempdir().unwrap();
        let store = Arc::new(HabitStore::new(dir.path().join("habits.json")));
        let handles: Vec<_> = (1..=20)
            .map(|day| {
                let store = Arc::clone(&store);
                thread::spawn(move || store.set_exercised(date(day), true).unwrap())
            })
            .collect();
        for handle in handles {
            handle.join().unwrap();
        }
        assert_eq!(store.exercise_days().unwrap().len(), 20);
    }
}
