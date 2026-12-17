//! What Weather keeps, in the app's own `files` folder:
//!
//! - `places.json`: every place, in order, exactly as 0.20.4 kept it (the same file, so nothing moves on the update).
//! - `weather/<place id>.json`: each place's last answers per source, 0.20.4's shape (`forecast::Raw`).
//! - `weather-app.json`: everything else: Weather's settings (0.20.4's `plenty_weather` keys, never the Open-Meteo
//!   key, which is sealed by the Keystore), the radar's range and picks, each widget's choices, the warnings already
//!   told, the sync marks, the shared settings (look, region, screenshots, the bin), App lock, the recycle bin and
//!   this phone's own state.
//!
//! On the first start after the update from 0.20.4 there's no `weather-app.json`: 0.20.4's settings files are read
//! once (`plenty_store::takeover`, then the engine's [`weather::takeover`]) and left where they are.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use plenty_store::takeover::{self, BinEntry, Pref};
use plenty_ui::lock::Lock;
use plenty_ui::shared::Shared;
use serde_json::{json, Map, Value};
use weather::forecast::Raw;
use weather::notify::Seen;
use weather::place::{self, Place};
use weather::settings::{RadarPrefs, Settings, WidgetPrefs};
use weather::sync::{Marks, Sends, KIND_PLACES, KIND_SETTINGS};

use crate::phone::Phone;

/// The file for everything but the places.
pub const APP_FILE: &str = "weather-app.json";
/// 0.20.4's places file (kept as it is).
pub const PLACES_FILE: &str = "places.json";
/// The folder of each place's last answers.
pub const WEATHER_DIR: &str = "weather";
/// The sealed secret's name for the Open-Meteo key.
pub const OM_KEY: &str = "om_key";

/// 0.20.4's settings files the takeover reads.
pub const OLD_FILES: [&str; 8] = [
    takeover::MAIN_PREFS,
    weather::settings::FILE,
    weather::settings::RADAR_FILE,
    weather::settings::WIDGETS_FILE,
    weather::notify::SEEN_FILE,
    "plenty_weather_sync",
    "plenty_connect_app",
    "plenty_connect",
];

/// This phone's own state: never exported, never sent.
#[derive(Debug, Clone, PartialEq)]
pub struct Own {
    /// First open is done.
    pub welcomed: bool,
    /// When the last sync finished (ms), or 0.
    pub last_sync: i64,
    /// The last sync's problem, in plain words.
    pub last_problem: Option<String>,
    /// How often to sync in the background (minutes).
    pub sync_minutes: i64,
    /// What this app sends.
    pub sends: Sends,
    /// Plenty Connect's pull mark for the `weather` collection.
    pub since: i64,
    /// The places record's marks.
    pub places_marks: Marks,
    /// The settings record's marks.
    pub settings_marks: Marks,
    /// What the settings record said when last sent or taken (without its time).
    pub settings_sig: String,
    /// Backups: OFF, DAILY or WEEKLY.
    pub backup_every: String,
    /// How many backups stay (the person's choice), else Plenty Core's 7 or 4.
    pub backup_keep: Option<usize>,
    /// The backup folder's address.
    pub backup_folder: Option<String>,
    /// A locked copy goes to Plenty Connect too.
    pub backup_to_connect: bool,
    /// When the last backup was made (ms).
    pub backup_last: i64,
    /// The last backup's problem.
    pub backup_problem: Option<String>,
    /// Sync through a folder: the folder's address.
    pub sync_folder: Option<String>,
    /// The folder's last sync (ms).
    pub folder_last: i64,
    /// The folder's last problem.
    pub folder_problem: Option<String>,
    /// Your person id on Plenty Connect, as last heard.
    pub person: Option<String>,
    /// The "Swipe for 48 hours →" hint has been shown.
    pub swipe_hinted: bool,
    /// Going online: OpenStreetMap's map is off (Pick on a map isn't offered).
    pub osm_off: bool,
}

impl Default for Own {
    fn default() -> Self {
        Own {
            welcomed: false,
            last_sync: 0,
            last_problem: None,
            sync_minutes: 15,
            sends: Sends::default(),
            since: 0,
            places_marks: Marks::default(),
            settings_marks: Marks::default(),
            settings_sig: String::new(),
            backup_every: "OFF".into(),
            backup_keep: None,
            backup_folder: None,
            backup_to_connect: false,
            backup_last: 0,
            backup_problem: None,
            sync_folder: None,
            folder_last: 0,
            folder_problem: None,
            person: None,
            swipe_hinted: false,
            osm_off: false,
        }
    }
}

/// Everything Weather keeps.
#[derive(Debug, Clone)]
pub struct Kept {
    /// The places, in order (My location first when there is one).
    pub places: Vec<Place>,
    /// Weather's settings (`om_key` only in memory, from the sealed secret).
    pub settings: Settings,
    /// The radar's range and each place's picked radar.
    pub radar: RadarPrefs,
    /// Each widget's choices, by its id.
    pub widgets: BTreeMap<i64, WidgetPrefs>,
    /// Warnings, rain and daily forecasts already told.
    pub seen: Seen,
    /// The shared settings.
    pub shared: Shared,
    /// App lock.
    pub lock: Lock,
    /// The recycle bin, newest first.
    pub bin: Vec<BinEntry>,
    /// This phone's own.
    pub own: Own,
    /// 0.20.4's Plenty Connect details, for the client to take over once; then empty.
    pub old_connect: BTreeMap<String, Value>,
    /// 0.20.4's Open-Meteo key, waiting to be sealed (the takeover); then None.
    pub key_to_seal: Option<String>,
    /// The last write failed (the phone is full).
    pub full: bool,
    files: Option<PathBuf>,
}

impl Default for Kept {
    fn default() -> Self {
        Kept::fresh(None)
    }
}

fn obj(v: Option<&Value>) -> Map<String, Value> {
    v.and_then(Value::as_object).cloned().unwrap_or_default()
}

fn plain(prefs: &BTreeMap<String, Pref>) -> Map<String, Value> {
    prefs.iter().map(|(k, v)| (k.clone(), v.plain())).collect()
}

/// A bin entry as it's kept (and in Weather's file's `bin` list).
pub(crate) fn bin_json(b: &BinEntry) -> Value {
    json!({"id": b.id, "kind": b.kind, "title": b.title, "detail": b.detail, "at": b.at, "data": b.data})
}

fn marks_json(m: &Marks) -> Value {
    json!({"changed": m.changed, "sent": m.sent, "rev": m.rev})
}

fn marks_of(v: Option<&Value>) -> Marks {
    let i = |k: &str| {
        v.and_then(|v| v.get(k))
            .and_then(Value::as_i64)
            .unwrap_or(0)
    };
    Marks {
        changed: i("changed"),
        sent: i("sent"),
        rev: i("rev"),
    }
}

/// Writes a file whole: a new file first, then put in place.
pub fn write_whole(path: &Path, bytes: &[u8]) -> bool {
    let tmp = path.with_extension("tmp");
    std::fs::write(&tmp, bytes).is_ok() && std::fs::rename(&tmp, path).is_ok()
}

/// A new place id: the time and a counter, as letters and digits.
pub fn new_id(now_ms: i64) -> String {
    use std::sync::atomic::{AtomicU64, Ordering};
    static N: AtomicU64 = AtomicU64::new(0);
    let n = N.fetch_add(1, Ordering::Relaxed);
    format!("p{:x}{:x}", now_ms.max(0), n)
}

/// The widgets' choices as 0.20.4's file wrote them (`place_<id>`, `style_<id>`, `bg_<id>`, `updated_<id>`).
pub fn widgets_map(widgets: &BTreeMap<i64, WidgetPrefs>) -> Map<String, Value> {
    let mut m = Map::new();
    for (id, w) in widgets {
        m.insert(format!("place_{id}"), json!(w.place));
        m.insert(format!("style_{id}"), json!(w.style));
        m.insert(format!("bg_{id}"), json!(w.background));
        m.insert(format!("updated_{id}"), json!(w.updated));
    }
    m
}

fn widgets_of(m: &Map<String, Value>) -> BTreeMap<i64, WidgetPrefs> {
    WidgetPrefs::ids(m)
        .into_iter()
        .filter_map(|id| WidgetPrefs::from_map(m, id).map(|w| (id, w)))
        .collect()
}

impl Kept {
    /// A new phone: no places, every setting at its default.
    pub fn fresh(files: Option<PathBuf>) -> Kept {
        Kept {
            places: Vec::new(),
            settings: Settings::new(),
            radar: RadarPrefs::default(),
            widgets: BTreeMap::new(),
            seen: Seen::new(),
            shared: Shared::default(),
            lock: Lock::from_prefs(&Map::new()),
            bin: Vec::new(),
            own: Own::default(),
            old_connect: BTreeMap::new(),
            key_to_seal: None,
            full: false,
            files,
        }
    }

    /// The app's `files` folder.
    pub fn files(&self) -> Option<&Path> {
        self.files.as_deref()
    }

    /// Opens what's kept in `files` (taking over from 0.20.4 the first time), or a fresh start.
    pub fn open(files: Option<&Path>, now_ms: i64) -> Kept {
        let Some(dir) = files else {
            return Kept::fresh(None);
        };
        let mut k = Kept::fresh(Some(dir.to_path_buf()));
        k.places = std::fs::read_to_string(dir.join(PLACES_FILE))
            .map(|t| place::read_list(&t, &mut || new_id(now_ms)))
            .unwrap_or_default();
        match std::fs::read_to_string(dir.join(APP_FILE))
            .ok()
            .and_then(|s| serde_json::from_str::<Value>(&s).ok())
        {
            Some(Value::Object(o)) => k.read_app(&o),
            _ => {
                if let Some(app_dir) = dir.parent() {
                    k.take_over(app_dir, now_ms);
                }
                k.save();
            }
        }
        k
    }

    /// Opens what's kept on this phone and puts the sealed Open-Meteo key in place (sealing 0.20.4's first).
    pub fn open_on(phone: &dyn Phone) -> Kept {
        let files = phone.files();
        let mut k = Kept::open(files.as_deref(), phone.now());
        k.seal_key(phone);
        k
    }

    /// 0.20.4's key goes into the Keystore's sealed storage (once); the key in use comes from there.
    pub fn seal_key(&mut self, phone: &dyn Phone) {
        if let Some(key) = self.key_to_seal.take() {
            if phone.keep_secret(OM_KEY, Some(&key)).is_err() {
                phone.log("takeover: the key couldn't be sealed");
            }
            self.save_app();
        }
        match phone.secret(OM_KEY).filter(|k| !k.trim().is_empty()) {
            Some(key) => {
                let _ = self.settings.set(OM_KEY, &Value::String(key));
            }
            None => self.settings.reset(OM_KEY),
        }
    }

    fn read_app(&mut self, o: &Map<String, Value>) {
        self.settings = Settings::from_map(&obj(o.get("settings")));
        self.settings.reset(OM_KEY);
        self.radar = RadarPrefs::from_map(&obj(o.get("radar")));
        self.widgets = widgets_of(&obj(o.get("widgets")));
        self.seen = Seen::from_map(&obj(o.get("seen")));
        self.shared = Shared::from_prefs(&obj(o.get("Prefs")));
        self.lock = Lock::from_prefs(&obj(o.get("lock")));
        self.bin = o
            .get("bin")
            .map(|b| takeover::read_bin(&b.to_string()).unwrap_or_default())
            .unwrap_or_default();
        self.old_connect = obj(o.get("old_connect")).into_iter().collect();
        self.key_to_seal = o
            .get("key_to_seal")
            .and_then(Value::as_str)
            .map(str::to_string);
        let p = obj(o.get("phone"));
        let b = |k: &str, d: bool| p.get(k).and_then(Value::as_bool).unwrap_or(d);
        let i = |k: &str| p.get(k).and_then(Value::as_i64);
        let s = |k: &str| {
            p.get(k)
                .and_then(Value::as_str)
                .filter(|v| !v.is_empty())
                .map(str::to_string)
        };
        let own = &mut self.own;
        own.welcomed = b("welcomed", false);
        own.last_sync = i("last_sync").unwrap_or(0);
        own.last_problem = s("last_problem");
        own.sync_minutes = i("sync_minutes").unwrap_or(15);
        own.sends = Sends {
            places: b("send_places", true),
            settings: b("send_settings", true),
        };
        own.since = i("since").unwrap_or(0);
        own.places_marks = marks_of(p.get("places_marks"));
        own.settings_marks = marks_of(p.get("settings_marks"));
        own.settings_sig = s("settings_sig").unwrap_or_default();
        own.backup_every = s("backup_every").unwrap_or_else(|| "OFF".into());
        own.backup_keep = i("backup_keep").and_then(|n| usize::try_from(n).ok());
        own.backup_folder = s("backup_folder");
        own.backup_to_connect = b("backup_to_connect", false);
        own.backup_last = i("backup_last").unwrap_or(0);
        own.backup_problem = s("backup_problem");
        own.sync_folder = s("sync_folder");
        own.folder_last = i("folder_last").unwrap_or(0);
        own.folder_problem = s("folder_problem");
        own.person = s("person");
        own.swipe_hinted = b("swipe_hinted", false);
        own.osm_off = b("osm_off", false);
    }

    /// 0.20.4's settings, radar, widgets, warnings told, sync marks, bin and Plenty Connect state, from its folder
    /// (`/data/data/org.plentysoftware.weather`). `places.json` is already where it was.
    pub fn take_over(&mut self, app_dir: &Path, now_ms: i64) {
        let left = takeover::read_left(app_dir, &OLD_FILES);
        let get = |n: &str| left.prefs.get(n).map(plain).unwrap_or_default();
        let prefs = get(takeover::MAIN_PREFS);
        self.shared = Shared::from_prefs(&prefs);
        self.lock = Lock::from_prefs(&prefs);
        let old = weather::takeover::Old {
            places_json: None,
            prefs: get(weather::settings::FILE),
            radar: get(weather::settings::RADAR_FILE),
            widgets: get(weather::settings::WIDGETS_FILE),
            seen: get(weather::notify::SEEN_FILE),
            sync: get("plenty_weather_sync"),
            format_temp: self.shared.region.temperature.clone(),
            format_units: self.shared.region.units.clone(),
        };
        let taken = weather::takeover::take(&old, &mut || new_id(now_ms));
        self.settings = taken.settings;
        self.key_to_seal = taken.om_key;
        self.radar = taken.radar;
        self.widgets = taken.widgets.into_iter().collect();
        self.seen = taken.seen;
        self.own.places_marks = taken.places_marks;
        self.own.settings_marks = taken.settings_marks;
        if let Some(t) = taken.format_temp {
            self.shared.region.temperature = t;
        }
        if let Some(u) = taken.format_units {
            self.shared.region.units = u;
        }
        // someone who used 0.20.4 has seen its first open
        self.own.welcomed = !old.prefs.is_empty() || !prefs.is_empty() || !self.places.is_empty();
        let app = get("plenty_connect_app");
        self.own.sync_minutes = app
            .get("sync_minutes")
            .and_then(Value::as_i64)
            .filter(|m| plenty_ui::settings::INTERVALS.contains(m))
            .unwrap_or(15);
        self.own.last_sync = app.get("last_sync").and_then(Value::as_i64).unwrap_or(0);
        self.own.last_problem = app
            .get("last_problem")
            .and_then(Value::as_str)
            .map(str::to_string);
        let off = |k: &str| app.get(k).and_then(Value::as_bool) == Some(false);
        if off("send_weather") {
            self.own.sends.places = false;
            self.own.sends.settings = false;
        }
        if off(&format!("send_{KIND_PLACES}")) {
            self.own.sends.places = false;
        }
        if off(&format!("send_{KIND_SETTINGS}")) {
            self.own.sends.settings = false;
        }
        self.old_connect = left
            .prefs
            .get("plenty_connect")
            .map(|m| m.iter().map(|(k, v)| (k.clone(), v.plain())).collect())
            .unwrap_or_default();
        if let Some(Ok(b)) = &left.bin {
            self.bin = b
                .iter()
                .filter(|e| e.kind == place::BIN_KIND)
                .cloned()
                .collect();
        }
    }

    /// Writes both files. False when either couldn't be written (the phone is full).
    pub fn save(&mut self) -> bool {
        let a = self.save_places();
        let b = self.save_app();
        a && b
    }

    /// Writes the places (`places.json`).
    pub fn save_places(&mut self) -> bool {
        let Some(dir) = self.files.clone() else {
            return true;
        };
        let ok = write_whole(
            &dir.join(PLACES_FILE),
            place::write_list(&self.places).as_bytes(),
        );
        self.full = !ok;
        ok
    }

    /// Writes everything else (`weather-app.json`).
    pub fn save_app(&mut self) -> bool {
        let Some(dir) = self.files.clone() else {
            return true;
        };
        let own = &self.own;
        let phone = json!({
            "welcomed": own.welcomed,
            "last_sync": own.last_sync,
            "last_problem": own.last_problem,
            "sync_minutes": own.sync_minutes,
            "send_places": own.sends.places,
            "send_settings": own.sends.settings,
            "since": own.since,
            "places_marks": marks_json(&own.places_marks),
            "settings_marks": marks_json(&own.settings_marks),
            "settings_sig": own.settings_sig,
            "backup_every": own.backup_every,
            "backup_keep": own.backup_keep,
            "backup_folder": own.backup_folder,
            "backup_to_connect": own.backup_to_connect,
            "backup_last": own.backup_last,
            "backup_problem": own.backup_problem,
            "sync_folder": own.sync_folder,
            "folder_last": own.folder_last,
            "folder_problem": own.folder_problem,
            "person": own.person,
            "swipe_hinted": own.swipe_hinted,
            "osm_off": own.osm_off,
        });
        let mut settings = self.settings.values().clone();
        // the key is sealed by the Keystore, never written here
        settings.remove(OM_KEY);
        let mut radar = Map::new();
        if let Some(km) = self.radar.km {
            radar.insert("km".into(), json!(km));
        }
        for (p, r) in &self.radar.picks {
            radar.insert(format!("radar_{p}"), json!(r));
        }
        let o = json!({
            "version": 1,
            "settings": Value::Object(settings),
            "radar": Value::Object(radar),
            "widgets": Value::Object(widgets_map(&self.widgets)),
            "seen": Value::Object(self.seen.to_map()),
            "Prefs": Value::Object(self.shared.to_prefs()),
            "lock": Value::Object(self.lock.to_prefs()),
            "bin": self.bin.iter().map(bin_json).collect::<Vec<_>>(),
            "old_connect": Value::Object(self.old_connect.clone().into_iter().collect()),
            "key_to_seal": self.key_to_seal,
            "phone": phone,
        });
        let ok = write_whole(&dir.join(APP_FILE), o.to_string().as_bytes());
        if !ok {
            self.full = true;
        }
        ok
    }

    /// Which place is showing (an index into the places).
    pub fn showing(&self) -> usize {
        place::showing(self.settings.int("selected"), self.places.len())
    }

    /// The place showing.
    pub fn place(&self) -> Option<&Place> {
        self.places.get(self.showing())
    }

    /// Shows the place at `i`.
    pub fn show(&mut self, i: usize) {
        let i = i.min(self.places.len().saturating_sub(1));
        let _ = self
            .settings
            .set("selected", &json!(i64::try_from(i).unwrap_or(0)));
    }

    /// Shows the place with this id (false when there's none).
    pub fn show_id(&mut self, id: &str) -> bool {
        match self.places.iter().position(|p| p.id == id) {
            Some(i) => {
                self.show(i);
                true
            }
            None => false,
        }
    }

    /// A place's kept answers.
    pub fn raw(&self, id: &str) -> Option<Raw> {
        let dir = self.files.as_ref()?;
        let text =
            std::fs::read_to_string(dir.join(WEATHER_DIR).join(format!("{}.json", safe(id))))
                .ok()?;
        Raw::from_json(&text)
    }

    /// Keeps a place's answers.
    pub fn keep_raw(&self, id: &str, raw: &Raw) {
        if let Some(dir) = self.files.as_ref() {
            let d = dir.join(WEATHER_DIR);
            let _ = std::fs::create_dir_all(&d);
            write_whole(
                &d.join(format!("{}.json", safe(id))),
                raw.to_json().as_bytes(),
            );
        }
    }

    /// Forgets a place's answers.
    pub fn forget_raw(&self, id: &str) {
        if let Some(dir) = self.files.as_ref() {
            let _ = std::fs::remove_file(dir.join(WEATHER_DIR).join(format!("{}.json", safe(id))));
        }
    }

    /// Marks every place's weather to be fetched again (a source changed), still showing what's kept.
    pub fn mark_all_stale(&self) {
        for p in &self.places {
            if let Some(mut r) = self.raw(&p.id) {
                r.mark_stale();
                self.keep_raw(&p.id, &r);
            }
        }
    }

    /// The places changed here: noted for sync.
    pub fn places_changed(&mut self, now_ms: i64) {
        self.own.places_marks.changed = now_ms.max(self.own.places_marks.changed + 1);
    }

    /// Weather's settings changed here: noted for sync when the record says something new.
    pub fn settings_changed(&mut self, now_ms: i64) {
        let rec = self.settings_record(0);
        let sig = weather::sync::settings_signature(&rec);
        if sig != self.own.settings_sig {
            self.own.settings_marks.changed = now_ms.max(self.own.settings_marks.changed + 1);
        }
    }

    /// The settings record (`look` is the shared settings file's look, region, format and privacy choices).
    pub fn settings_record(&self, changed: i64) -> Value {
        let mut look = self.shared.to_prefs();
        for k in ["plenty_secure_screen", "plenty_screenshots_asked"] {
            look.remove(k);
        }
        let mut l = Map::new();
        l.insert("plenty_settings".into(), json!(1));
        l.insert("Prefs".into(), Value::Object(look));
        weather::sync::settings_record(&self.settings, &l, &self.radar, changed)
    }

    /// Puts a removed place in the bin (or, with the bin off, nowhere). Returns its bin id.
    pub fn to_bin(&mut self, p: &Place, now_ms: i64) -> Option<String> {
        if !self.shared.use_bin || p.mine {
            return None;
        }
        let data = p.bin_data()?;
        let id = format!("{}-{now_ms}-{}", place::BIN_KIND, self.bin.len());
        self.bin.insert(
            0,
            BinEntry {
                id: id.clone(),
                kind: place::BIN_KIND.into(),
                title: p.name.clone(),
                detail: p.area.clone(),
                at: now_ms,
                data,
            },
        );
        Some(id)
    }

    /// Empties out entries older than 30 days.
    pub fn tidy_bin(&mut self, now_ms: i64) {
        let keep = 30 * 24 * 60 * 60 * 1000;
        self.bin.retain(|b| now_ms - b.at < keep);
    }

    /// Brings a place back from the bin whole; true when it came back.
    pub fn restore_from_bin(&mut self, bin_id: &str, now_ms: i64) -> bool {
        let Some(pos) = self.bin.iter().position(|b| b.id == bin_id) else {
            return false;
        };
        let e = self.bin.remove(pos);
        let back = matches!(
            place::restore(&mut self.places, &e.data, &mut || new_id(now_ms)),
            Some(place::Added::New(_))
        );
        if back {
            self.places_changed(now_ms);
        }
        back
    }
}

/// A place id as a file name (letters, digits, `-` and `_` only).
fn safe(id: &str) -> String {
    id.chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
        .take(64)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fake::Fake;

    fn old_app() -> tempfile::TempDir {
        let d = tempfile::tempdir().unwrap();
        let root = d.path();
        std::fs::create_dir_all(root.join("shared_prefs")).unwrap();
        std::fs::create_dir_all(root.join("files")).unwrap();
        let w = |n: &str, t: &str| std::fs::write(root.join(n), t).unwrap();
        w(
            "shared_prefs/Prefs.xml",
            "<map><boolean name=\"plenty_bold\" value=\"true\" /><string name=\"plenty_format_temperature\">c</string></map>",
        );
        w(
            "shared_prefs/plenty_weather.xml",
            "<map><int name=\"selected\" value=\"1\" /><string name=\"om_key\">abc123</string><string name=\"om_mode\">key</string><string name=\"unit_wind\">kn</string><int name=\"n_every\" value=\"60\" /><boolean name=\"was_units_moved_to_format\" value=\"true\" /></map>",
        );
        w(
            "shared_prefs/plenty_weather_radar.xml",
            "<map><int name=\"km\" value=\"256\" /><string name=\"radar_9f1c\">19</string></map>",
        );
        w(
            "shared_prefs/plenty_weather_widgets.xml",
            "<map><string name=\"place_41\">mine</string><string name=\"style_41\">forecast</string><string name=\"bg_41\">clear</string><boolean name=\"updated_41\" value=\"true\" /></map>",
        );
        w(
            "shared_prefs/plenty_weather_seen.xml",
            "<map><long name=\"9f1c|w1|5\" value=\"1796594400000\" /></map>",
        );
        w(
            "shared_prefs/plenty_weather_sync.xml",
            "<map><long name=\"places_changed\" value=\"10\" /><long name=\"places_sent\" value=\"10\" /><long name=\"rev_places\" value=\"4\" /></map>",
        );
        w(
            "shared_prefs/plenty_connect.xml",
            "<map><string name=\"server\">abc</string></map>",
        );
        w(
            "files/places.json",
            r#"[{"id":"mine","name":"My location","area":"QLD 4817","lat":-19.31,"lon":146.73,"mine":true,"geohash":"rk864uf","tz":"Australia\/Brisbane"},{"id":"9f1c","name":"Cairns","area":"QLD","lat":-16.92,"lon":145.77,"mine":false,"geohash":null,"tz":null}]"#,
        );
        w(
            "files/plenty_recycle_bin.json",
            r#"[{"id":"b1","kind":"weather_place","title":"Hobart","at":1,"data":"{\"id\":\"h\",\"name\":\"Hobart\",\"area\":\"TAS\",\"lat\":-42.88,\"lon\":147.33,\"mine\":false}"},{"id":"b2","kind":"note","at":2}]"#,
        );
        d
    }

    #[test]
    fn takes_over_0204_once_and_seals_the_key() {
        let d = old_app();
        let files = d.path().join("files");
        let mut phone = Fake::new();
        phone.files = Some(files.clone());
        let k = Kept::open_on(&phone);
        assert!(k.own.welcomed);
        assert_eq!(k.places.len(), 2);
        assert_eq!(k.places[1].id, "9f1c");
        assert_eq!(k.showing(), 1);
        assert_eq!(k.settings.text("unit_wind"), "kn");
        assert_eq!(k.radar.range(), 256);
        assert_eq!(k.radar.pick("9f1c"), Some("19"));
        assert_eq!(
            k.widgets.get(&41).map(|w| w.background.as_str()),
            Some("clear")
        );
        assert!(k.seen.get("9f1c|w1|5").is_some());
        assert_eq!(k.own.places_marks.rev, 4);
        assert!(!k.own.places_marks.should_send(), "nothing resent");
        assert!(k.shared.choices.bold);
        assert_eq!(k.bin.len(), 1, "only Weather's kind");
        assert_eq!(
            k.old_connect.get("server").and_then(Value::as_str),
            Some("abc")
        );
        // the key went into sealed storage, and isn't in the file
        assert_eq!(
            phone.secrets.borrow().get(OM_KEY).map(String::as_str),
            Some("abc123")
        );
        assert_eq!(k.settings.text("om_key"), "abc123");
        let file = std::fs::read_to_string(files.join(APP_FILE)).unwrap();
        assert!(!file.contains("abc123"));
        // 0.20.4's files stay where they were
        assert!(d.path().join("shared_prefs/plenty_weather.xml").exists());
        // the second start reads the new file
        let again = Kept::open_on(&phone);
        assert_eq!(again.radar.range(), 256);
        assert_eq!(again.settings.text("om_key"), "abc123");
        assert_eq!(again.widgets.len(), 1);
    }

    #[test]
    fn a_new_phone_starts_fresh_and_keeps_what_changes() {
        let d = tempfile::tempdir().unwrap();
        let files = d.path().join("files");
        std::fs::create_dir_all(&files).unwrap();
        let mut k = Kept::open(Some(&files), 10);
        assert!(!k.own.welcomed);
        assert!(k.places.is_empty());
        k.places
            .push(Place::new("a", "Cairns", "QLD", -16.92, 145.77));
        k.places
            .push(Place::new("b", "Hobart", "TAS", -42.88, 147.33));
        k.show(1);
        k.lock.on = true;
        let p = k.places.remove(1);
        let id = k.to_bin(&p, 20).unwrap();
        assert!(k.save());
        let mut back = Kept::open(Some(&files), 30);
        assert_eq!(back.places.len(), 1);
        assert!(back.lock.on);
        assert!(back.restore_from_bin(&id, 40));
        assert_eq!(back.places.len(), 2);
        assert!(back.own.places_marks.should_send());
    }

    #[test]
    fn settings_changes_are_noted_only_when_new() {
        let mut k = Kept::default();
        k.settings_changed(100);
        assert_eq!(k.own.settings_marks.changed, 100);
        k.own.settings_sig = weather::sync::settings_signature(&k.settings_record(0));
        k.settings_changed(200);
        assert_eq!(k.own.settings_marks.changed, 100, "the same settings");
        k.settings.set("unit_wind", &json!("kn")).unwrap();
        k.settings_changed(300);
        assert_eq!(k.own.settings_marks.changed, 300);
    }
}
