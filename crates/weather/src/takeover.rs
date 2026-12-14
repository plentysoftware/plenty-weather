//! The takeover from 0.20.4 (the handover's §9): today's files are read once, checked, and handed to Plenty Core's
//! store. Old files are only read, never changed. Plenty Core reads the `shared_prefs` XML files
//! (`plenty_store::takeover::read_prefs`) and gives each as a map; this turns them into Weather's own.
//!
//! | 0.20.4 file | What happens |
//! |---|---|
//! | `files/places.json` | every place, in order, ids unchanged |
//! | `shared_prefs/plenty_weather.xml` | the settings; `selected` and `om_server` stay this phone's; `om_key` moves to Plenty Core's sealed storage; `was_*` read, not carried |
//! | `shared_prefs/plenty_weather_radar.xml` | the range and each place's radar |
//! | `shared_prefs/plenty_weather_widgets.xml` | each widget's choices, exactly (a widget keeps its background) |
//! | `shared_prefs/plenty_weather_seen.xml` | warnings already told, so none is told twice |
//! | `shared_prefs/plenty_weather_sync.xml` | the sync marks, as they are, so nothing already sent is sent again |
//! | `files/weather/` | not carried: fetched again on first open |
//! | the shared bin's `weather_place` entries, the shared look, lock and region | Plenty Core's own takeover |

use serde_json::{Map, Value};

use crate::notify::Seen;
use crate::place::{read_list, Place};
use crate::settings::{RadarPrefs, Settings, WidgetPrefs};
use crate::sync::{Marks, KIND_PLACES, KIND_SETTINGS};
use crate::units::moved_to_format;

/// What 0.20.4 left, as read by Plenty Core.
#[derive(Debug, Clone, Default)]
pub struct Old {
    /// `files/places.json`'s text (none when there's no file).
    pub places_json: Option<String>,
    /// `plenty_weather`'s values.
    pub prefs: Map<String, Value>,
    /// `plenty_weather_radar`'s values.
    pub radar: Map<String, Value>,
    /// `plenty_weather_widgets`'s values.
    pub widgets: Map<String, Value>,
    /// `plenty_weather_seen`'s values.
    pub seen: Map<String, Value>,
    /// `plenty_weather_sync`'s values.
    pub sync: Map<String, Value>,
    /// Format's temperature choice now ("" not set).
    pub format_temp: String,
    /// Format's units choice now ("" not set).
    pub format_units: String,
}

/// What the new app keeps.
#[derive(Debug, Clone, PartialEq)]
pub struct Taken {
    /// The places, in order.
    pub places: Vec<Place>,
    /// Weather's settings (with `selected` and `om_server`; never `om_key`).
    pub settings: Settings,
    /// The Open-Meteo key, for Plenty Core's sealed storage (never the plain settings).
    pub om_key: Option<String>,
    /// The radar's range and picks.
    pub radar: RadarPrefs,
    /// Each widget's choices, by its id.
    pub widgets: Vec<(i64, WidgetPrefs)>,
    /// Warnings already told.
    pub seen: Seen,
    /// The places record's marks.
    pub places_marks: Marks,
    /// The settings record's marks.
    pub settings_marks: Marks,
    /// Format's temperature to set, from a very old Weather's own choice (when Format has none).
    pub format_temp: Option<String>,
    /// Format's units to set, likewise.
    pub format_units: Option<String>,
}

/// Takes over 0.20.4's files.
pub fn take(old: &Old, new_id: &mut dyn FnMut() -> String) -> Taken {
    let places = old
        .places_json
        .as_deref()
        .map(|t| read_list(t, new_id))
        .unwrap_or_default();
    let mut settings = Settings::from_map(&old.prefs);
    let om_key = Some(settings.text("om_key")).filter(|k| !k.trim().is_empty());
    settings.reset("om_key");
    let widgets = WidgetPrefs::ids(&old.widgets)
        .into_iter()
        .filter_map(|id| WidgetPrefs::from_map(&old.widgets, id).map(|w| (id, w)))
        .collect();
    // the old units were moved to Format by 0.20.0; a phone that skipped it gets them moved now
    let text = |k: &str| {
        old.prefs
            .get(k)
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string()
    };
    let already = old
        .prefs
        .get("was_units_moved_to_format")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let (format_temp, format_units) = if already {
        (None, None)
    } else {
        moved_to_format(
            &text("unit_temp"),
            &text("unit_rain"),
            &text("unit_distance"),
            &old.format_temp,
            &old.format_units,
        )
    };
    // exactly as they were: what was sent isn't sent again, and a change 0.20.4 hadn't sent yet still goes
    let marks = |kind: &str| Marks::from_map(&old.sync, kind);
    Taken {
        places,
        settings,
        om_key,
        radar: RadarPrefs::from_map(&old.radar),
        widgets,
        seen: Seen::from_map(&old.seen),
        places_marks: marks(KIND_PLACES),
        settings_marks: marks(KIND_SETTINGS),
        format_temp,
        format_units,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn obj(v: Value) -> Map<String, Value> {
        v.as_object().cloned().unwrap_or_default()
    }

    #[test]
    fn everything_comes_across() {
        let old = Old {
            places_json: Some(r#"[{"id":"mine","name":"My location","area":"QLD 4814","lat":-19.26,"lon":146.82,"mine":true,"geohash":"rk86kvu","tz":"Australia\/Brisbane"},{"id":"9f1c","name":"Cairns","area":"QLD","lat":-16.92,"lon":145.77,"mine":false,"geohash":null,"tz":null}]"#.into()),
            prefs: obj(json!({"selected": 1, "om_key": "abc123", "om_mode": "key", "unit_wind": "kn", "n_every": 60,
                "tiles": "wind,rain,moon", "was_units_moved_to_format": true, "unit_temp": "f"})),
            radar: obj(json!({"km": 256, "radar_9f1c": "19"})),
            widgets: obj(json!({"place_41": "mine", "style_41": "forecast", "bg_41": "clear", "updated_41": true, "place_42": "first"})),
            seen: obj(json!({"9f1c|QLD_PW014|1765000000000": 1765000000000_i64, "rain|mine": 5})),
            sync: obj(json!({"places_changed": 50, "places_sent": 40, "settings_changed": 7, "settings_sent": 7, "rev_places": 3})),
            ..Old::default()
        };
        let mut n = 0;
        let t = take(&old, &mut || {
            n += 1;
            format!("new{n}")
        });
        assert_eq!(t.places.len(), 2);
        assert_eq!(t.places[0].id, "mine");
        assert_eq!(t.places[0].timezone.as_deref(), Some("Australia/Brisbane"));
        assert_eq!(t.places[1].id, "9f1c");
        assert_eq!(t.settings.int("selected"), 1);
        assert_eq!(t.settings.text("om_mode"), "key");
        assert_eq!(t.settings.text("om_key"), "");
        assert_eq!(t.om_key.as_deref(), Some("abc123"));
        assert_eq!(t.settings.tiles(), vec!["wind", "rain", "moon"]);
        assert_eq!(t.radar.range(), 256);
        assert_eq!(t.radar.pick("9f1c"), Some("19"));
        assert_eq!(t.widgets.len(), 2);
        assert_eq!(t.widgets[0].1.background, "clear");
        assert_eq!(t.widgets[1].1.background, "app");
        assert_eq!(t.seen.get("rain|mine"), Some(5));
        // a change 0.20.4 hadn't sent yet still goes; what it sent doesn't go again
        assert!(t.places_marks.should_send());
        assert_eq!(t.places_marks.rev, 3);
        assert!(!t.settings_marks.should_send());
        assert_eq!((t.format_temp, t.format_units), (None, None));
    }

    #[test]
    fn nothing_there_and_old_units() {
        let t = take(&Old::default(), &mut String::new);
        assert!(t.places.is_empty());
        assert_eq!(t.om_key, None);
        assert_eq!(t.radar.range(), 128);
        let very_old = Old {
            prefs: obj(json!({"unit_temp": "f", "unit_rain": "in", "unit_distance": "mi"})),
            places_json: Some("not json".into()),
            ..Old::default()
        };
        let t = take(&very_old, &mut String::new);
        assert_eq!(t.format_temp.as_deref(), Some("f"));
        assert_eq!(t.format_units.as_deref(), Some("imperial"));
        assert!(t.places.is_empty());
    }
}
