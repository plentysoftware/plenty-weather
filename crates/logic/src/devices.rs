//! Sync through a folder and sync with another device over the Wi-Fi (0.20.4's `WeatherPhoneSync`): plenty-sync
//! carries Weather's two records, `places` and `settings`, each with the same id on every device (its kind), so both
//! devices' places are one record, the newest change winning as on Plenty Connect. Nothing is ever deleted by another
//! device. What this app sends filters both ways. The folder's round is here ([folder_round]); the Wi-Fi's is Plenty
//! Core's runner (`plenty_sync::phone::runner`) with [WeatherRecords], run by the app while the phone isn't joined to
//! Plenty Connect (which keeps the same two records in step then, so nothing goes twice).

use std::sync::{Arc, Mutex, MutexGuard};

use plenty_sync::phone::core::{Core, Records, Store as PhoneStore};
use plenty_sync::phone::folder::{self, Folder, Locking, Memory};
use plenty_sync::phone::ledger::Ledger;
use serde_json::{json, Map, Value};

use crate::keep::{write_whole, Kept};

/// The ledger's file (this app's own, in `files`).
pub const LEDGER_FILE: &str = "weather-devices.json";

/// The background job that syncs with the paired devices (at the next whole interval on the clock, so paired devices
/// meet).
pub const JOB: &str = "weather_other_sync";

/// When the next background sync with the paired devices runs (in seconds from now), from how often Weather syncs
/// (at least every 15 minutes).
pub fn next_in(now: i64, minutes: i64) -> i64 {
    plenty_sync::phone::runner::delay_to_slot(now, minutes.max(15)) / 1000
}

/// Weather's records for plenty-sync.
pub struct WeatherRecords {
    /// What's kept.
    pub kept: Arc<Mutex<Kept>>,
}

impl WeatherRecords {
    fn k(&self) -> MutexGuard<'_, Kept> {
        self.kept.lock().unwrap_or_else(|e| e.into_inner())
    }
}

impl PhoneStore for WeatherRecords {
    fn records(&self, collection: &str) -> Result<Records, String> {
        if collection != weather::sync::COLLECTION {
            return Ok(Vec::new());
        }
        let k = self.k();
        let mut look = Map::new();
        look.insert("plenty_settings".into(), json!(1));
        let rec = k.settings_record(k.own.settings_marks.changed);
        let records = vec![
            (
                weather::sync::KIND_PLACES.to_string(),
                weather::sync::places_record(&k.places, k.own.places_marks.changed),
            ),
            (weather::sync::KIND_SETTINGS.to_string(), rec),
        ];
        Ok(k.own
            .sends
            .filter(&records)
            .into_iter()
            .filter_map(|(id, v)| v.as_object().map(|o| (id.clone(), o.clone())))
            .collect())
    }

    fn changed_of(&self, _c: &str, data: &Map<String, Value>) -> Option<i64> {
        data.get("changed").and_then(Value::as_i64)
    }

    fn shared_id_of(&self, _c: &str, local: &str, _d: &Map<String, Value>) -> Option<String> {
        Some(local.to_string())
    }

    fn write(
        &self,
        _c: &str,
        local: Option<&str>,
        data: &Map<String, Value>,
    ) -> Result<Option<String>, String> {
        let kind = data
            .get("kind")
            .and_then(Value::as_str)
            .or(local)
            .unwrap_or_default()
            .to_string();
        let mut k = self.k();
        let rev = if kind == weather::sync::KIND_PLACES {
            k.own.places_marks.rev
        } else {
            k.own.settings_marks.rev
        };
        if crate::connect::take_record(&mut k, &kind, &Value::Object(data.clone()), rev) {
            k.save();
        }
        Ok(Some(kind))
    }

    fn delete(&self, _c: &str, _local: &str) -> Result<(), String> {
        Ok(())
    }
}

fn read_json(path: &std::path::Path) -> Value {
    std::fs::read_to_string(path)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or(Value::Null)
}

/// This phone's ledger and the folder's memory, as kept.
pub fn load(files: Option<&std::path::Path>, me: &str) -> (Ledger, Memory) {
    let v = files
        .map(|f| read_json(&f.join(LEDGER_FILE)))
        .unwrap_or(Value::Null);
    let ledger = v
        .get("ledger")
        .and_then(Ledger::from_json)
        .filter(|l| l.me == me)
        .unwrap_or_else(|| Ledger::new(me));
    let mut memory = Memory::default();
    if let Some(seen) = v.get("seen").and_then(Value::as_object) {
        memory.seen = seen
            .iter()
            .filter_map(|(k, v)| Some((k.clone(), v.as_str()?.to_string())))
            .collect();
    }
    memory.written = v.get("written").and_then(Value::as_i64);
    (ledger, memory)
}

/// Keeps the ledger and the folder's memory.
pub fn save(files: Option<&std::path::Path>, ledger: &Ledger, memory: &Memory) {
    if let Some(f) = files {
        let v = json!({"ledger": ledger.to_json(), "seen": memory.seen, "written": memory.written});
        write_whole(&f.join(LEDGER_FILE), v.to_string().as_bytes());
    }
}

/// One round with the sync folder. Returns how many things changed here, or the problem in words.
pub fn folder_round(
    kept: &Arc<Mutex<Kept>>,
    dir: &dyn Folder,
    me: &str,
    name: &str,
    now: i64,
) -> Result<usize, String> {
    let files = kept
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .files()
        .map(std::path::Path::to_path_buf);
    let (ledger, mut memory) = load(files.as_deref(), me);
    let store = WeatherRecords { kept: kept.clone() };
    let mut core = Core::new(
        ledger,
        vec![weather::sync::COLLECTION.into()],
        vec![],
        &store,
        None,
    );
    if !core.scan(now) {
        return Err(crate::w("wa_sync_problem"));
    }
    let key_for = |_: &[u8], _: u32| None;
    let locking = Locking {
        own: None,
        key_for: &key_for,
    };
    let r = folder::round(&mut core, crate::APP, name, dir, &locking, &mut memory, now);
    save(files.as_deref(), &core.ledger, &memory);
    match r.problem.or(core.problem.clone()) {
        Some(p) => Err(p),
        None => Ok(core.changed),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fake::MONDAY;
    use plenty_sync::phone::folder::DirFolder;
    use weather::place::Place;

    #[test]
    fn the_next_sync_with_a_device_is_on_the_clock() {
        // seven minutes past a quarter hour, every 15 minutes: the next quarter hour, eight minutes on
        let seven_past = 1_796_551_620_000;
        assert_eq!(next_in(seven_past, 15), 8 * 60);
        // never more often than every 15 minutes
        assert_eq!(next_in(seven_past, 1), 8 * 60);
        // an hour: the next whole hour on the clock
        assert!(next_in(seven_past, 60) <= 60 * 60);
    }

    #[test]
    fn two_phones_meet_in_a_folder() {
        let shared = tempfile::tempdir().unwrap();
        let a_files = tempfile::tempdir().unwrap();
        let b_files = tempfile::tempdir().unwrap();
        let mut a = Kept::open(Some(a_files.path()), MONDAY);
        a.places
            .push(Place::new("c", "Cairns", "QLD", -16.92, 145.77));
        a.places_changed(MONDAY);
        let a = Arc::new(Mutex::new(a));
        let b = Arc::new(Mutex::new(Kept::open(Some(b_files.path()), MONDAY)));
        let dir = DirFolder(shared.path().to_path_buf());
        folder_round(&a, &dir, "phone-aaaa", "Phone A", MONDAY).unwrap();
        folder_round(&b, &dir, "phone-bbbb", "Phone B", MONDAY + 1000).unwrap();
        let bk = b.lock().unwrap();
        assert_eq!(bk.places.len(), 1);
        assert_eq!(bk.places[0].name, "Cairns");
    }
}
