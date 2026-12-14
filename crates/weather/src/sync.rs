//! Weather on Plenty Connect, phone-to-phone and folder sync (0.20.4's `WeatherSync` and `WeatherPhoneSync`): two
//! records, the person's own only (always private), in the `weather` collection, the newest change winning:
//!
//! - `<personId>.places`: `{"kind":"places","changed":<ms>,"places":[{id,name,area,lat,lon,mine:false,geohash}]}`
//!   (not My location: that's wherever each phone is; no `tz`)
//! - `<personId>.settings`: `{"kind":"settings","changed":<ms>,"weather":{…},"look":{…},"radarKm":128}` (never
//!   `om_key`, `om_server`, `om_mode` or `selected`)
//!
//! The weather itself is never sent. "What this app sends" has two switches, Your places and Settings and colours;
//! every sync path goes through [`Sends`].

use serde_json::{Map, Value};

use crate::json::{opt_i64, to_android};
use crate::place::{Place, MAX_PLACES};
use crate::settings::{RadarPrefs, Settings, RANGES};
use crate::words::w;

/// The collection.
pub const COLLECTION: &str = "weather";
/// The name of Weather's pull state on Plenty Connect (0.20.4's `ConnectPull(…, "weather")`).
pub const PULL_NAME: &str = "weather";
/// The places record's kind.
pub const KIND_PLACES: &str = "places";
/// The settings record's kind.
pub const KIND_SETTINGS: &str = "settings";
/// A sync isn't started again within this of the last (ms), unless asked.
pub const MIN_GAP_MS: i64 = 30_000;
/// A settings change is sent this long after it's made (seconds).
pub const SETTINGS_DELAY_S: u64 = 10;

/// A record's id: `<personId>.places` or `<personId>.settings`.
pub fn record_id(person: &str, kind: &str) -> String {
    format!("{person}.{kind}")
}

/// The kind a record id belongs to, for this person.
pub fn kind_of_id(person: &str, id: &str) -> Option<&'static str> {
    [KIND_PLACES, KIND_SETTINGS]
        .into_iter()
        .find(|k| id == record_id(person, k))
}

/// One of the two "What this app sends" switches.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SendKind {
    /// Your places.
    Places,
    /// Settings and colours.
    Settings,
}

impl SendKind {
    /// Both, in the page's order.
    pub const ALL: [SendKind; 2] = [SendKind::Places, SendKind::Settings];

    /// Its key (0.20.4's `Connect.sends(c, kind)`): the record kind.
    pub fn key(self) -> &'static str {
        match self {
            SendKind::Places => KIND_PLACES,
            SendKind::Settings => KIND_SETTINGS,
        }
    }

    /// Its words.
    pub fn words(self) -> String {
        w(match self {
            SendKind::Places => "w_sync_places",
            SendKind::Settings => "w_sync_settings",
        })
    }

    /// From a record kind.
    pub fn of(kind: &str) -> Option<SendKind> {
        match kind {
            KIND_PLACES => Some(SendKind::Places),
            KIND_SETTINGS => Some(SendKind::Settings),
            _ => None,
        }
    }
}

/// The two switches, both on by default (and on takeover).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sends {
    /// Your places.
    pub places: bool,
    /// Settings and colours.
    pub settings: bool,
}

impl Default for Sends {
    fn default() -> Self {
        Sends {
            places: true,
            settings: true,
        }
    }
}

impl Sends {
    /// Whether a switch is on.
    pub fn is_on(&self, k: SendKind) -> bool {
        match k {
            SendKind::Places => self.places,
            SendKind::Settings => self.settings,
        }
    }

    /// Turns a switch on or off.
    pub fn set(&mut self, k: SendKind, on: bool) {
        match k {
            SendKind::Places => self.places = on,
            SendKind::Settings => self.settings = on,
        }
    }

    /// Whether a record of this kind may be sent or taken (unknown kinds never).
    pub fn allows(&self, kind: &str) -> bool {
        SendKind::of(kind).is_some_and(|k| self.is_on(k))
    }

    /// Whether data from elsewhere (its `kind` field) may be taken.
    pub fn allows_data(&self, data: &Value) -> bool {
        data.get("kind")
            .and_then(Value::as_str)
            .is_some_and(|k| self.allows(k))
    }

    /// The records (kind, data) that may go or come.
    pub fn filter<'a>(&self, records: &'a [(String, Value)]) -> Vec<&'a (String, Value)> {
        records.iter().filter(|(k, _)| self.allows(k)).collect()
    }
}

/// The places record.
pub fn places_record(places: &[Place], changed: i64) -> Value {
    let list: Vec<Value> = places
        .iter()
        .filter(|p| !p.mine)
        .map(|p| {
            let mut v = p.to_json();
            if let Some(o) = v.as_object_mut() {
                o.remove("tz");
            }
            v
        })
        .collect();
    let mut o = Map::new();
    o.insert("kind".into(), Value::from(KIND_PLACES));
    o.insert("changed".into(), Value::from(changed));
    o.insert("places".into(), Value::Array(list));
    Value::Object(o)
}

/// The settings record. `look` is Plenty Core's shared settings file for the look, region, format and privacy
/// choices people make (passed through as it is).
pub fn settings_record(
    s: &Settings,
    look: &Map<String, Value>,
    radar: &RadarPrefs,
    changed: i64,
) -> Value {
    let mut o = Map::new();
    o.insert("kind".into(), Value::from(KIND_SETTINGS));
    o.insert("changed".into(), Value::from(changed));
    o.insert("weather".into(), Value::Object(s.sync_values()));
    o.insert("look".into(), Value::Object(look.clone()));
    o.insert("radarKm".into(), Value::from(radar.range()));
    Value::Object(o)
}

/// What the settings record says, without when it changed: the same settings give the same text, so settings
/// that just came from another phone aren't counted as a change made here and sent straight back.
pub fn settings_signature(record: &Value) -> String {
    let mut v = record.clone();
    if let Some(o) = v.as_object_mut() {
        o.remove("changed");
    }
    to_android(&v)
}

/// Places from another phone: theirs replace this phone's (up to 200, never as My location), My location stays
/// first, a place this phone already knows keeps the time zone it learned. Gives the new list and the ids whose
/// kept weather can be forgotten.
pub fn apply_places(here: &[Place], data: &Value) -> Option<(Vec<Place>, Vec<String>)> {
    let list = data.get("places")?.as_array()?;
    let incoming: Vec<Place> = list
        .iter()
        .take(MAX_PLACES)
        .filter_map(|v| Place::from_json(v, &mut || uuid_like(v)))
        .map(|mut p| {
            p.mine = false;
            if let Some(old) = here.iter().find(|h| h.id == p.id) {
                p.timezone = old.timezone.clone().or(p.timezone);
            }
            p
        })
        .collect();
    let mut out: Vec<Place> = here.iter().filter(|p| p.mine).cloned().collect();
    let gone: Vec<String> = here
        .iter()
        .filter(|h| !h.mine && !incoming.iter().any(|p| p.id == h.id))
        .map(|h| h.id.clone())
        .collect();
    out.extend(incoming);
    Some((out, gone))
}

// a place from another phone always has an id; one without gets its spot's geohash, so both phones agree
fn uuid_like(v: &Value) -> String {
    let lat = v.get("lat").and_then(crate::json::value_f64).unwrap_or(0.0);
    let lon = v.get("lon").and_then(crate::json::value_f64).unwrap_or(0.0);
    format!("p-{}", crate::geo::geohash(lat, lon, 9))
}

/// Settings from another phone: Weather's own (each checked, never a key, a server or which place is showing),
/// the radar's range (only a known one). Gives the `look` part for Plenty Core to apply, and how many of Weather's
/// changed.
pub fn apply_settings(
    s: &mut Settings,
    radar: &mut RadarPrefs,
    data: &Value,
) -> (Option<Map<String, Value>>, usize) {
    let changed = data
        .get("weather")
        .and_then(Value::as_object)
        .map_or(0, |w| s.apply(w));
    if let Some(km) = data.get("radarKm").and_then(crate::json::value_i64) {
        if RANGES.contains(&km) {
            radar.set_range(km);
        }
    }
    (
        data.get("look").and_then(Value::as_object).cloned(),
        changed,
    )
}

/// The marks kept for each record (0.20.4's `plenty_weather_sync`): when it last changed here, what was last sent
/// or taken, and the server's revision.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Marks {
    /// When it last changed on this phone (or the change taken).
    pub changed: i64,
    /// The change last sent or taken.
    pub sent: i64,
    /// The server's revision.
    pub rev: i64,
}

impl Marks {
    /// From the sync file's values for a kind (`places_changed`, `places_sent`, `rev_places`).
    pub fn from_map(values: &Map<String, Value>, kind: &str) -> Marks {
        Marks {
            changed: opt_i64(values, &format!("{kind}_changed")),
            sent: opt_i64(values, &format!("{kind}_sent")),
            rev: opt_i64(values, &format!("rev_{kind}")),
        }
    }

    /// Whether a record from elsewhere is taken: it's newer than anything here, or this phone has nothing of its own
    /// yet (a new phone).
    pub fn should_take(&self, theirs: i64) -> bool {
        theirs > self.changed || (self.changed == 0 && self.sent == 0)
    }

    /// Taken: what was taken counts as sent and as the last change.
    pub fn took(&mut self, theirs: i64, rev: i64) {
        self.changed = theirs;
        self.sent = theirs;
        self.rev = rev;
    }

    /// Whether this phone's change still needs sending.
    pub fn should_send(&self) -> bool {
        self.changed > self.sent
    }

    /// The server kept it.
    pub fn sent_ok(&mut self, changed: i64, rev: i64) {
        self.sent = changed;
        self.rev = rev;
    }

    /// After leaving the server: start again from nothing next time (the last change here stays).
    pub fn forget(&mut self) {
        self.sent = 0;
        self.rev = 0;
    }
}

/// One change to send: `{"c":"weather","id":…,"base":rev,"share":"private","data":…}`.
pub fn change(person: &str, kind: &str, rev: i64, data: &Value) -> Value {
    let mut o = Map::new();
    o.insert("c".into(), Value::from(COLLECTION));
    o.insert("id".into(), Value::from(record_id(person, kind)));
    o.insert("base".into(), Value::from(rev));
    o.insert("share".into(), Value::from("private"));
    o.insert("data".into(), data.clone());
    Value::Object(o)
}

/// The push's body: `{"lastWins":true,"changes":[…]}`.
pub fn push_body(changes: Vec<Value>) -> Value {
    let mut o = Map::new();
    o.insert("lastWins".into(), Value::from(true));
    o.insert("changes".into(), Value::Array(changes));
    Value::Object(o)
}

/// Whether the server keeps Weather's records: its hello lists "weather" in `features` or `collections` (never a
/// version number).
pub fn server_has_weather(hello: &Value) -> bool {
    ["features", "collections"].iter().any(|k| {
        hello
            .get(k)
            .and_then(Value::as_array)
            .is_some_and(|a| a.iter().any(|v| v.as_str() == Some(COLLECTION)))
    })
}

/// "Your Plenty Connect server needs an update before Weather can sync…"
pub fn needs_update_words() -> String {
    w("w_sync_needs_server")
}

/// Why the server didn't keep something, in plain words (its error codes).
pub fn refused_words(error: Option<&str>) -> String {
    w(match error {
        Some("full" | "too-big") => "w_sync_full",
        Some("private-only") => "w_sync_private_only",
        Some("taken" | "not-allowed" | "forbidden") => "w_sync_not_yours",
        _ => "w_sync_refused",
    })
}

/// Phone-to-phone and folder sync: the same two records, each with the same id on every phone (its kind), so both
/// phones' places are one record. Nothing is ever deleted by another phone.
pub fn phone_records(
    places: &[Place],
    places_changed: i64,
    s: &Settings,
    look: &Map<String, Value>,
    radar: &RadarPrefs,
    settings_changed: i64,
) -> Vec<(String, Value)> {
    vec![
        (KIND_PLACES.into(), places_record(places, places_changed)),
        (
            KIND_SETTINGS.into(),
            settings_record(s, look, radar, settings_changed),
        ),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn obj(v: Value) -> Map<String, Value> {
        v.as_object().cloned().unwrap_or_default()
    }

    #[test]
    fn records() {
        let mut mine = Place::new("mine", "My location", "", -19.26, 146.82);
        mine.mine = true;
        let mut c = Place::new("a", "Cairns", "QLD", -16.92, 145.77);
        c.timezone = Some("Australia/Brisbane".into());
        c.geohash = Some("rhzxyz1".into());
        let r = places_record(&[mine, c], 1700);
        assert_eq!(
            to_android(&r),
            r#"{"kind":"places","changed":1700,"places":[{"id":"a","name":"Cairns","area":"QLD","lat":-16.92,"lon":145.77,"mine":false,"geohash":"rhzxyz1"}]}"#
        );
        let mut s = Settings::new();
        for (k, v) in [
            ("om_key", json!("k")),
            ("om_mode", json!("key")),
            ("selected", json!(1)),
            ("unit_wind", json!("kn")),
        ] {
            s.set(k, &v).unwrap();
        }
        let mut radar = RadarPrefs::default();
        radar.set_range(256);
        let look = obj(json!({"plenty_settings": 1, "Prefs": {"plenty_theme_mode": 2}}));
        let rec = settings_record(&s, &look, &radar, 99);
        assert_eq!(
            to_android(&rec),
            r#"{"kind":"settings","changed":99,"weather":{"unit_wind":"kn"},"look":{"plenty_settings":1,"Prefs":{"plenty_theme_mode":2}},"radarKm":256}"#
        );
        assert_eq!(
            settings_signature(&rec),
            settings_signature(&settings_record(&s, &look, &radar, 5))
        );
        assert_eq!(record_id("ab12", KIND_PLACES), "ab12.places");
        assert_eq!(kind_of_id("ab12", "ab12.settings"), Some(KIND_SETTINGS));
        assert_eq!(kind_of_id("ab12", "cd34.settings"), None);
        assert_eq!(phone_records(&[], 0, &s, &look, &radar, 0).len(), 2);
    }

    #[test]
    fn taking_from_another_phone() {
        let mut mine = Place::new("mine", "My location", "", -19.26, 146.82);
        mine.mine = true;
        let mut old = Place::new("a", "Cairns", "QLD", -16.92, 145.77);
        old.timezone = Some("Australia/Brisbane".into());
        let here = vec![mine, old, Place::new("b", "Gone", "", -30.0, 150.0)];
        let data = json!({"kind": "places", "changed": 5, "places": [
            {"id": "a", "name": "Cairns", "area": "QLD", "lat": -16.92, "lon": 145.77, "mine": false, "geohash": null},
            {"id": "c", "name": "Hobart", "area": "TAS", "lat": -42.88, "lon": 147.33, "mine": true},
            {"name": "No id", "lat": -27.47, "lon": 153.02},
            {"id": "x", "lat": 0, "lon": 0}
        ]});
        let (list, gone) = apply_places(&here, &data).unwrap();
        assert_eq!(
            list.iter().map(|p| p.id.as_str()).collect::<Vec<_>>(),
            vec!["mine", "a", "c", "p-r7hgdp1z8"]
        );
        assert_eq!(list[1].timezone.as_deref(), Some("Australia/Brisbane"));
        assert!(!list[2].mine);
        assert_eq!(gone, vec!["b"]);
        assert!(apply_places(&here, &json!({"kind": "places"})).is_none());

        let mut s = Settings::new();
        s.set("om_mode", &json!("own")).unwrap();
        let mut radar = RadarPrefs::default();
        let (look, n) = apply_settings(
            &mut s,
            &mut radar,
            &json!({"kind": "settings", "weather": {"om_key": "x", "src_now": "om", "om_mode": "public"}, "look": {"Prefs": {}}, "radarKm": 512}),
        );
        assert_eq!(n, 2);
        assert_eq!(s.text("om_key"), "");
        assert_eq!(s.text("om_mode"), "public");
        assert_eq!(radar.range(), 512);
        assert!(look.is_some());
        apply_settings(&mut s, &mut radar, &json!({"radarKm": 100}));
        assert_eq!(radar.range(), 512);
    }

    #[test]
    fn marks() {
        let m = Marks::from_map(
            &obj(json!({"places_changed": 10, "places_sent": 5, "rev_places": 3})),
            KIND_PLACES,
        );
        assert_eq!(
            m,
            Marks {
                changed: 10,
                sent: 5,
                rev: 3
            }
        );
        assert!(m.should_send());
        assert!(m.should_take(11));
        assert!(!m.should_take(10));
        assert!(Marks::default().should_take(0));
        let mut t = m;
        t.took(20, 7);
        assert!(!t.should_send());
        t.changed = 30;
        t.sent_ok(30, 8);
        assert_eq!(
            t,
            Marks {
                changed: 30,
                sent: 30,
                rev: 8
            }
        );
        t.forget();
        assert_eq!((t.sent, t.rev), (0, 0));
        let body = push_body(vec![change(
            "ab12",
            KIND_PLACES,
            3,
            &json!({"kind": "places"}),
        )]);
        assert_eq!(
            to_android(&body),
            r#"{"lastWins":true,"changes":[{"c":"weather","id":"ab12.places","base":3,"share":"private","data":{"kind":"places"}}]}"#
        );
    }

    #[test]
    fn sends_and_the_server() {
        let mut s = Sends::default();
        assert!(s.allows("places") && s.allows("settings") && !s.allows("weather"));
        s.set(SendKind::Places, false);
        assert!(!s.allows_data(&json!({"kind": "places"})));
        assert!(s.allows_data(&json!({"kind": "settings"})));
        let recs = vec![
            ("places".to_string(), json!(1)),
            ("settings".to_string(), json!(2)),
        ];
        assert_eq!(s.filter(&recs).len(), 1);
        assert_eq!(SendKind::Places.words(), "Your places");
        assert_eq!(SendKind::Settings.words(), "Settings and colours");
        assert!(server_has_weather(
            &json!({"version": "0.20.0", "features": ["weather", "parcels"], "collections": ["notes"]})
        ));
        assert!(server_has_weather(
            &json!({"collections": ["notes", "weather"]})
        ));
        assert!(!server_has_weather(
            &json!({"version": "9.0.0", "collections": ["notes"]})
        ));
        assert!(!server_has_weather(&json!({})));
        assert!(refused_words(Some("too-big")).contains("is full"));
        assert!(refused_words(Some("private-only")).contains("only keeps"));
        assert!(refused_words(Some("forbidden")).contains("didn't let"));
        assert!(refused_words(None).contains("this time"));
        assert!(needs_update_words().starts_with("Your Plenty Connect server needs an update"));
    }
}
