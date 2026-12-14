//! Weather's own file, both ways (0.20.4's `WeatherData`): `plenty-weather-YYYY-MM-DD-HHmm.json`, holding
//! `{"app":"weather","version":1,"places":[…],"settings":{…}}`, written exactly as 0.20.4 writes it (Android's
//! `toString(2)`). Files from 0.20.4 come in here and files from here go into 0.20.4. Bringing one in adds the places
//! that aren't already here (never as My location) and takes only Weather's own settings, each checked. The same
//! JSON is what Plenty Core's backups keep for Weather; how many backups are kept is Plenty Core's (and the
//! person's) choice, never the engine's.

use serde_json::{Map, Value};

use crate::geo;
use crate::json::to_android_pretty;
use crate::place::{Place, MAX_PLACES, SAME_KM};
use crate::settings::Settings;
use crate::words::{count, w};

/// The biggest file looked at.
pub const MAX_IMPORT_BYTES: usize = 2 * 1024 * 1024;
/// The file's type.
pub const MIME: &str = "application/json";

/// The file name for an export made at `at` (the phone's local time).
pub fn file_name(at: jiff::civil::DateTime) -> String {
    format!(
        "plenty-weather-{:04}-{:02}-{:02}-{:02}{:02}.json",
        at.year(),
        at.month(),
        at.day(),
        at.hour(),
        at.minute()
    )
}

/// The file's JSON: your places (not My location), then Weather's settings ([`Settings::snapshot`]).
pub fn export_json(places: &[Place], settings: &Settings) -> Value {
    let mut o = Map::new();
    o.insert("app".into(), Value::from("weather"));
    o.insert("version".into(), Value::from(1));
    o.insert(
        "places".into(),
        Value::Array(
            places
                .iter()
                .filter(|p| !p.mine)
                .map(Place::to_json)
                .collect(),
        ),
    );
    o.insert("settings".into(), Value::Object(settings.snapshot()));
    Value::Object(o)
}

/// The file's text, laid out as 0.20.4's.
pub fn export(places: &[Place], settings: &Settings) -> String {
    to_android_pretty(&export_json(places, settings))
}

/// Why a file couldn't be brought in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImportError {
    /// Not JSON, or not `"app":"weather"`.
    NotWeather,
    /// Over 2 MB.
    TooBig,
}

impl ImportError {
    /// In plain words (both as 0.20.4: "That isn't a Weather file").
    pub fn words(self) -> String {
        w("w_import_not_weather")
    }
}

/// What bringing a file in found.
#[derive(Debug, Clone, PartialEq)]
pub struct Imported {
    /// The places to add, in order, each with a new id.
    pub added: Vec<Place>,
    /// The file's settings, if any: give them to [`Settings::apply`].
    pub settings: Option<Map<String, Value>>,
}

impl Imported {
    /// "Added 3 places".
    pub fn words(&self) -> String {
        count("w_imported", self.added.len() as i64)
    }
}

/// Brings in a file (`existing`: the places here already): up to the first 200 places, each checked, never as My
/// location, skipping any within 2 km of one already here or already added.
pub fn import(
    bytes: &[u8],
    existing: &[Place],
    new_id: &mut dyn FnMut() -> String,
) -> Result<Imported, ImportError> {
    if bytes.len() > MAX_IMPORT_BYTES {
        return Err(ImportError::TooBig);
    }
    let v: Value = serde_json::from_slice(bytes).map_err(|_| ImportError::NotWeather)?;
    let o = v.as_object().ok_or(ImportError::NotWeather)?;
    if crate::json::opt_string(o, "app") != "weather" {
        return Err(ImportError::NotWeather);
    }
    let mut added: Vec<Place> = Vec::new();
    if let Some(list) = o.get("places").and_then(Value::as_array) {
        for v in list.iter().take(MAX_PLACES) {
            let Some(mut p) = Place::from_json(v, &mut || String::new()) else {
                continue;
            };
            p.mine = false;
            let near = existing
                .iter()
                .chain(added.iter())
                .any(|o| geo::km(o.lat, o.lon, p.lat, p.lon) < SAME_KM);
            if near {
                continue;
            }
            p.id = new_id();
            added.push(p);
        }
    }
    Ok(Imported {
        added,
        settings: o.get("settings").and_then(Value::as_object).cloned(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn ids() -> impl FnMut() -> String {
        let mut n = 0;
        move || {
            n += 1;
            format!("new{n}")
        }
    }

    #[test]
    fn the_file_name() {
        assert_eq!(
            file_name(jiff::civil::date(2026, 12, 4).at(9, 5, 0, 0)),
            "plenty-weather-2026-12-04-0905.json"
        );
    }

    #[test]
    fn refuses_what_isnt_a_weather_file() {
        for bad in [
            &b"not json"[..],
            b"[1]",
            b"{}",
            b"{\"app\":\"clock\"}",
            b"",
            b"\xff",
        ] {
            assert_eq!(import(bad, &[], &mut ids()), Err(ImportError::NotWeather));
        }
        let big = vec![b' '; MAX_IMPORT_BYTES + 1];
        assert_eq!(import(&big, &[], &mut ids()), Err(ImportError::TooBig));
        assert_eq!(ImportError::TooBig.words(), "That isn't a Weather file");
        let none = import(br#"{"app":"weather"}"#, &[], &mut ids()).unwrap();
        assert_eq!(none.words(), "Added 0 places");
        assert_eq!(none.settings, None);
    }

    #[test]
    fn adds_only_new_places() {
        let here = vec![Place::new("a", "Cairns", "QLD", -16.92, 145.77)];
        let file = json!({"app": "weather", "version": 1, "places": [
            {"id": "x", "name": "Cairns again", "lat": -16.921, "lon": 145.771},
            {"id": "mine", "name": "My location", "lat": -19.31, "lon": 146.73, "mine": true},
            {"id": "y", "name": "Same spot twice", "lat": -19.311, "lon": 146.731},
            {"id": "z", "name": "Broken", "lat": 0, "lon": 0}
        ], "settings": {"unit_wind": "kn"}});
        let got = import(file.to_string().as_bytes(), &here, &mut ids()).unwrap();
        assert_eq!(got.words(), "Added 1 place");
        assert_eq!(got.added[0].id, "new1");
        assert!(!got.added[0].mine);
        assert_eq!(got.settings.unwrap()["unit_wind"], "kn");
        let many: Vec<Value> = (0..300)
            .map(|i| json!({"lat": -40.0 + i as f64 * 0.1, "lon": 140.0}))
            .collect();
        let lots = import(
            json!({"app": "weather", "places": many})
                .to_string()
                .as_bytes(),
            &[],
            &mut ids(),
        )
        .unwrap();
        assert_eq!(lots.added.len(), MAX_PLACES);
    }

    #[test]
    fn export_leaves_out_my_location() {
        let mut mine = Place::new("mine", "My location", "", -19.31, 146.73);
        mine.mine = true;
        let mut s = Settings::new();
        s.set("om_key", &json!("secret")).unwrap();
        let text = export(
            &[mine, Place::new("a", "Cairns", "QLD", -16.92, 145.77)],
            &s,
        );
        assert!(!text.contains("My location"));
        assert!(!text.contains("secret"));
        assert!(text.starts_with("{\n  \"app\": \"weather\",\n  \"version\": 1,\n  \"places\": [\n    {\n      \"id\": \"a\","));
        assert!(text.ends_with("  \"settings\": {}\n}"));
    }
}
