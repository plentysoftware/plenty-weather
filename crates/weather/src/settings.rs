//! Weather's settings (0.20.4's `WeatherPrefs`, the `plenty_weather` file): every key with its default and what it
//! allows, which stay on this phone (`phoneOnly`: `selected`, `om_key`, `om_server`), which a file may only set to
//! a safe value (`om_mode` only back to `public`), the "Stays on this phone" note, and the radar's and widgets'
//! own choices (`plenty_weather_radar`, `plenty_weather_widgets`).
//!
//! Two ways in:
//! - [`check`]: strict, for a settings page.
//! - [`Settings::apply`]: 0.20.4's way for settings from elsewhere (another phone, a file, Plenty Connect): a known
//!   key with the right kind of value Weather can use; anything else is skipped; never a phone-only or secret key.

use serde_json::{Map, Value};

use crate::openmeteo::{self, Endpoint};
use crate::units;
use crate::words::{fill, list, w};

/// The settings file's name (`shared_prefs/plenty_weather.xml`).
pub const FILE: &str = "plenty_weather";
/// "bom"
pub const BOM: &str = "bom";
/// "om"
pub const OM: &str = "om";
/// "off"
pub const OFF: &str = "off";

/// The Today screen's tiles, in their default order.
pub const TILES: [&str; 12] = [
    "wind",
    "rain",
    "air",
    "humidity",
    "uv",
    "visibility",
    "pressure",
    "feels",
    "sun",
    "moon",
    "fire",
    "pollen",
];

/// What kind of value a setting takes, its default and what it allows.
#[derive(Debug, Clone, Copy)]
pub enum Kind {
    /// A switch.
    Bool(bool),
    /// A whole number from `min` to `max`; `clamp`: one from elsewhere out of range is brought into it (else
    /// refused).
    Int {
        /// The default.
        default: i64,
        /// The least allowed.
        min: i64,
        /// The most allowed.
        max: i64,
        /// Bring one from elsewhere into range.
        clamp: bool,
    },
    /// Text that `check` allows.
    Text {
        /// The default.
        default: &'static str,
        /// What's allowed.
        check: fn(&str) -> bool,
    },
}

/// One setting.
#[derive(Debug, Clone, Copy)]
pub struct Setting {
    /// Its key, exactly as 0.20.4's.
    pub key: &'static str,
    /// Its kind, default and range.
    pub kind: Kind,
}

impl Setting {
    /// Its default as JSON.
    pub fn default_value(&self) -> Value {
        match self.kind {
            Kind::Bool(b) => Value::from(b),
            Kind::Int { default, .. } => Value::from(default),
            Kind::Text { default, .. } => Value::from(default),
        }
    }
}

const fn b(key: &'static str, default: bool) -> Setting {
    Setting {
        key,
        kind: Kind::Bool(default),
    }
}

const fn i(key: &'static str, default: i64, min: i64, max: i64, clamp: bool) -> Setting {
    Setting {
        key,
        kind: Kind::Int {
            default,
            min,
            max,
            clamp,
        },
    }
}

const fn t(key: &'static str, default: &'static str, check: fn(&str) -> bool) -> Setting {
    Setting {
        key,
        kind: Kind::Text { default, check },
    }
}

fn plain(v: &str, max: usize) -> bool {
    v.chars().count() <= max && !v.chars().any(|c| (c as u32) < 0x20)
}

/// The tiles setting's text: empty, or known tile ids separated by commas.
pub fn ok_tiles(v: &str) -> bool {
    v.is_empty() || v.split(',').all(|x| TILES.contains(&x))
}

/// Every setting people choose, in 0.20.4's `DEFAULTS` order, then this phone's own.
pub const SETTINGS: &[Setting] = &[
    t("unit_wind", "", |v| units::WIND_CHOICES.contains(&v)),
    t("unit_pressure", "", |v| {
        units::PRESSURE_CHOICES.contains(&v)
    }),
    t("src_forecast", BOM, |v| v == BOM || v == OM),
    t("src_now", BOM, |v| v == BOM || v == OM),
    t("src_warnings", BOM, |v| v == BOM || v == OFF),
    t("src_radar", BOM, |v| v == BOM || v == OFF),
    t("src_air", OM, |v| v == OM || v == OFF),
    t("om_model", "best_match", |v| openmeteo::MODELS.contains(&v)),
    t("om_mode", "public", |v| {
        ["public", "key", "own"].contains(&v)
    }),
    t(
        "tiles",
        "wind,rain,air,humidity,uv,visibility,pressure,feels,sun,moon,fire,pollen",
        ok_tiles,
    ),
    b("n_warnings", true),
    b("n_urgent", true),
    b("n_rain", true),
    i("n_daily", -1, -1, 1439, false),
    t("n_places", "all", |v| v == "all" || v == "first"),
    i("n_every", 30, 15, 1440, true),
    b("share_today", true),
    i("widget_every", 60, 0, 1440, false),
    // this phone's own
    i("selected", 0, 0, i32::MAX as i64, true),
    t("om_key", "", |v| plain(v, 500)),
    t("om_server", "", |v| {
        plain(v, 2000) && (v.is_empty() || v.starts_with("https://"))
    }),
];

/// Settings that stay on this phone: never sent, never in a file or a backup, never taken from one.
pub const PHONE_ONLY: [&str; 3] = ["selected", "om_key", "om_server"];

/// Settings a file may set only to a safe value (0.20.4's `GUARDED`): `om_mode` back to "public"; `selected`
/// never.
pub const GUARDED: [(&str, Option<&str>); 2] = [("om_mode", Some("public")), ("selected", None)];

/// Settings left out of the Plenty Connect settings record (0.20.4's `LOCAL_KEYS`): this phone's own, and how
/// this phone reaches Open-Meteo.
pub const NOT_SYNCED: [&str; 4] = ["selected", "om_key", "om_server", "om_mode"];

/// The "Stays on this phone" note's parts, each with the phone-only settings it stands for.
pub const STAYS_PARTS: [(&str, &[&str]); 6] = [
    ("w_stays_weather", &[]),
    ("w_stays_mine", &[]),
    ("w_stays_showing", &["selected"]),
    ("w_stays_open_meteo", &["om_key", "om_server"]),
    ("w_stays_widgets", &[]),
    ("w_stays_told", &[]),
];

/// "Stays on this phone, never sent: the weather itself and the radar pictures, My location, which place is
/// showing, your Open-Meteo key and server, your widgets and the warnings already told about."
pub fn stays_on_phone_note() -> String {
    let parts: Vec<String> = STAYS_PARTS.iter().map(|(k, _)| w(k)).collect();
    fill("w_stays_title", &[&list(&parts)])
}

/// A setting by its key.
pub fn find(key: &str) -> Option<&'static Setting> {
    SETTINGS.iter().find(|s| s.key == key)
}

/// A setting that stays on this phone.
pub fn is_phone_only(key: &str) -> bool {
    PHONE_ONLY.contains(&key)
}

/// A secret by its name, as Plenty's shared rules see one (keys, servers, addresses, passwords, tokens…): never
/// written to a file or sent, never read from one.
pub fn is_secret(name: &str) -> bool {
    const ANYWHERE: [&str; 19] = [
        "password",
        "passcode",
        "passphrase",
        "pincode",
        "pattern",
        "token",
        "secret",
        "cookie",
        "session",
        "protection",
        "protected_folder",
        "server",
        "address",
        "lock_timestamp",
        "retry",
        "countdown",
        "keystore",
        "passkey",
        "apikey",
    ];
    const WORDS: [&str; 8] = [
        "pin", "pins", "key", "keys", "hash", "hashes", "url", "urls",
    ];
    let lower = name.to_lowercase();
    if ANYWHERE.iter().any(|s| lower.contains(s)) {
        return true;
    }
    let mut words: Vec<String> = Vec::new();
    let mut cur = String::new();
    let mut prev_small = false;
    for c in name.chars() {
        if !c.is_ascii_alphanumeric() {
            words.push(std::mem::take(&mut cur));
            prev_small = false;
            continue;
        }
        if c.is_ascii_uppercase() && prev_small {
            words.push(std::mem::take(&mut cur));
        }
        prev_small = c.is_ascii_lowercase() || c.is_ascii_digit();
        cur.push(c);
    }
    words.push(cur);
    words
        .iter()
        .any(|w| WORDS.contains(&w.to_lowercase().as_str()))
        || WORDS.iter().any(|w| lower.ends_with(w))
}

/// Why a setting was refused.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SettingError {
    /// Weather has no setting by that name.
    Unknown,
    /// The wrong kind of value.
    WrongKind,
    /// A number outside the setting's range.
    OutOfRange,
    /// Text the setting doesn't allow.
    NotAllowed,
}

fn whole(v: &Value) -> Option<i64> {
    let n = v.as_number()?;
    n.as_i64().or_else(|| {
        n.as_f64()
            .filter(|f| f.is_finite() && f.fract() == 0.0 && f.abs() < 9.0e18)
            .map(|f| f as i64)
    })
}

/// A value for a settings page: allowed exactly as it is, or refused with why.
pub fn check(key: &str, value: &Value) -> Result<Value, SettingError> {
    let s = find(key).ok_or(SettingError::Unknown)?;
    match s.kind {
        Kind::Bool(_) => value
            .as_bool()
            .map(Value::from)
            .ok_or(SettingError::WrongKind),
        Kind::Int { min, max, .. } => {
            let n = whole(value).ok_or(SettingError::WrongKind)?;
            if (min..=max).contains(&n) {
                Ok(Value::from(n))
            } else {
                Err(SettingError::OutOfRange)
            }
        }
        Kind::Text { check, .. } => {
            let v = value.as_str().ok_or(SettingError::WrongKind)?;
            if check(v) {
                Ok(Value::from(v))
            } else {
                Err(SettingError::NotAllowed)
            }
        }
    }
}

/// A setting from elsewhere as Weather can use it (0.20.4's `PlentySettingsRules.accept` with Weather's rules):
/// the right kind (a whole number, never a fraction or one that doesn't fit an `int`), allowed text only, `n_every`
/// brought into 15 to 1440; `None` for anything else.
pub fn accept(key: &str, value: &Value) -> Option<Value> {
    let s = find(key)?;
    match s.kind {
        Kind::Bool(_) => value.as_bool().map(Value::from),
        Kind::Int {
            min, max, clamp, ..
        } => {
            let n = whole(value)?;
            if n < i64::from(i32::MIN) || n > i64::from(i32::MAX) {
                return None;
            }
            if clamp {
                Some(Value::from(n.clamp(min, max)))
            } else if (min..=max).contains(&n) {
                Some(Value::from(n))
            } else {
                None
            }
        }
        Kind::Text { check, .. } => value.as_str().filter(|v| check(v)).map(Value::from),
    }
}

/// Weather's settings on this phone: the ones set (as 0.20.4's settings file kept them), the rest at their defaults.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Settings {
    values: Map<String, Value>,
}

impl Settings {
    /// Nothing set.
    pub fn new() -> Self {
        Settings::default()
    }

    /// From the settings file's values (the takeover from 0.20.4's `plenty_weather`): every known value Weather
    /// can use is taken, phone-only ones included; `was_*` and anything unknown left behind.
    pub fn from_map(values: &Map<String, Value>) -> Self {
        let mut s = Settings::new();
        for (k, v) in values {
            if let Some(ok) = accept(k, v) {
                s.values.insert(k.clone(), ok);
            }
        }
        s
    }

    /// The values set.
    pub fn values(&self) -> &Map<String, Value> {
        &self.values
    }

    /// A setting's value (its default when not set; `None` for an unknown key).
    pub fn get(&self, key: &str) -> Option<Value> {
        let s = find(key)?;
        Some(
            self.values
                .get(key)
                .cloned()
                .unwrap_or_else(|| s.default_value()),
        )
    }

    /// A switch.
    pub fn bool(&self, key: &str) -> bool {
        self.get(key).and_then(|v| v.as_bool()).unwrap_or(false)
    }

    /// A whole number.
    pub fn int(&self, key: &str) -> i64 {
        self.get(key).and_then(|v| v.as_i64()).unwrap_or(0)
    }

    /// Text.
    pub fn text(&self, key: &str) -> String {
        self.get(key)
            .and_then(|v| v.as_str().map(str::to_string))
            .unwrap_or_default()
    }

    /// Sets a value from a settings page.
    pub fn set(&mut self, key: &str, value: &Value) -> Result<(), SettingError> {
        let v = check(key, value)?;
        self.values.insert(key.to_string(), v);
        Ok(())
    }

    /// Back to its default.
    pub fn reset(&mut self, key: &str) {
        self.values.remove(key);
    }

    /// Reset all settings: everything but this phone's own goes back to its default (places are left alone).
    pub fn reset_all(&mut self) {
        self.values.retain(|k, _| is_phone_only(k));
    }

    /// Takes settings from another phone, a Weather file or a settings file: only Weather's own, each as a value
    /// Weather can use; never a phone-only or secret one; a guarded one only to its safe value, and only when
    /// that's a change. Gives how many changed.
    pub fn apply(&mut self, incoming: &Map<String, Value>) -> usize {
        let mut changed = 0;
        for (k, v) in incoming {
            if is_phone_only(k) || is_secret(k) {
                continue;
            }
            let Some(ok) = accept(k, v) else { continue };
            if let Some((_, safe)) = GUARDED.iter().find(|(g, _)| g == k) {
                let Some(safe) = safe else { continue };
                if ok.as_str() != Some(*safe)
                    || self
                        .get(k)
                        .and_then(|c| c.as_str().map(str::to_string))
                        .as_deref()
                        == Some(*safe)
                {
                    continue;
                }
            }
            if self.values.get(k) != Some(&ok) {
                self.values.insert(k.clone(), ok);
                changed += 1;
            }
        }
        changed
    }

    /// Weather's settings as they go into a file (0.20.4's `toJson`): the ones set, sorted by key, never a
    /// phone-only or secret one.
    pub fn snapshot(&self) -> Map<String, Value> {
        let mut keys: Vec<&String> = self
            .values
            .keys()
            .filter(|k| !is_phone_only(k) && !is_secret(k))
            .collect();
        keys.sort();
        keys.into_iter()
            .filter_map(|k| self.values.get(k).map(|v| (k.clone(), v.clone())))
            .collect()
    }

    /// The `weather` part of the Plenty Connect settings record: [`Settings::snapshot`] without `om_mode`.
    pub fn sync_values(&self) -> Map<String, Value> {
        let mut m = self.snapshot();
        for k in NOT_SYNCED {
            m.remove(k);
        }
        m
    }

    /// Where Open-Meteo requests go, from `om_mode`, `om_key` and `om_server`.
    pub fn open_meteo(&self) -> Endpoint {
        Endpoint::from_settings(
            &self.text("om_mode"),
            &self.text("om_key"),
            &self.text("om_server"),
        )
    }

    /// The Today screen's tiles, in order (unknown ids left out).
    pub fn tiles(&self) -> Vec<&'static str> {
        let text = self.text("tiles");
        text.split(',')
            .filter_map(|x| TILES.iter().copied().find(|t| *t == x))
            .collect()
    }

    /// How often warnings are checked (minutes), always 15 to 1440.
    pub fn check_every(&self) -> i64 {
        self.int("n_every").clamp(15, 1440)
    }

    /// The units to show: Format's (`metric`, `fahrenheit`, from Plenty Core's region) and Weather's own wind and
    /// pressure choices.
    pub fn units(&self, metric: bool, fahrenheit: bool) -> units::Units {
        units::Units::pick(
            metric,
            fahrenheit,
            &self.text("unit_wind"),
            &self.text("unit_pressure"),
        )
    }
}

/// A tile's name ("Wind", "Sunrise and sunset"…).
pub fn tile_name(id: &str) -> String {
    if TILES.contains(&id) {
        w(&format!("w_tile_{id}"))
    } else {
        id.to_string()
    }
}

/// A setting's choices on its page, as (value, words), in the page's order. `metric` and `h24` come from Format.
pub fn choices(key: &str, metric: bool, h24: bool) -> Vec<(Value, String)> {
    let text = |list: &[(&str, &str)]| -> Vec<(Value, String)> {
        list.iter().map(|(v, k)| (Value::from(*v), w(k))).collect()
    };
    let ints = |list: &[(i64, &str)]| -> Vec<(Value, String)> {
        list.iter().map(|(v, k)| (Value::from(*v), w(k))).collect()
    };
    match key {
        "src_forecast" => text(&[(BOM, "w_opt_bom"), (OM, "w_opt_open_meteo")]),
        "src_now" => text(&[(BOM, "w_opt_nearest_station"), (OM, "w_opt_open_meteo")]),
        "src_radar" | "src_warnings" => text(&[(BOM, "w_opt_bom"), (OFF, "w_opt_off")]),
        "src_air" => text(&[(OM, "w_opt_open_meteo"), (OFF, "w_opt_off")]),
        "om_mode" => text(&[
            ("public", "w_opt_free"),
            ("key", "w_opt_my_key"),
            ("own", "w_opt_my_server"),
        ]),
        "om_model" => openmeteo::MODELS
            .iter()
            .map(|m| (Value::from(*m), openmeteo::model_name(m)))
            .collect(),
        "unit_wind" => units::WIND_CHOICES
            .iter()
            .map(|u| {
                let words = if u.is_empty() {
                    units::follow_format(metric, true)
                } else {
                    units::name(u)
                };
                (Value::from(*u), words)
            })
            .collect(),
        "unit_pressure" => units::PRESSURE_CHOICES
            .iter()
            .map(|u| {
                let words = if u.is_empty() {
                    units::follow_format(metric, false)
                } else {
                    units::name(u)
                };
                (Value::from(*u), words)
            })
            .collect(),
        "n_places" => text(&[("all", "w_opt_all_places"), ("first", "w_opt_first_place")]),
        "n_every" => ints(&[
            (15, "w_opt_every_15"),
            (30, "w_opt_every_30"),
            (60, "w_opt_every_60"),
            (180, "w_opt_every_180"),
        ]),
        "n_daily" => {
            let mut v = vec![(Value::from(-1), w("w_off"))];
            for m in [360, 390, 420, 450, 480, 510, 540] {
                v.push((Value::from(m), crate::time::clock(m, h24)));
            }
            v
        }
        "widget_every" => ints(&[
            (30, "w_opt_widget_30"),
            (60, "w_opt_widget_60"),
            (120, "w_opt_widget_120"),
            (180, "w_opt_widget_180"),
            (0, "w_opt_widget_0"),
        ]),
        _ => Vec::new(),
    }
}

/// The API key row's value: "None" or "Added" (the key itself is never shown).
pub fn key_value(key: &str) -> String {
    w(if key.trim().is_empty() {
        "w_opt_key_none"
    } else {
        "w_opt_key_added"
    })
}

/// The server row's value: the address without "https://", or "Not set".
pub fn server_value(server: &str) -> String {
    let s = server.trim_start_matches("https://");
    if s.trim().is_empty() {
        w("w_opt_not_set")
    } else {
        s.to_string()
    }
}

/// What the server address box gives: `Ok(address)` to keep ("" for none), or the problem's words.
pub fn server_entry(typed: &str) -> Result<String, String> {
    let v = typed.trim();
    if v.is_empty() || v == "https://" {
        Ok(String::new())
    } else if v.starts_with("https://") {
        Ok(v.to_string())
    } else {
        Err(w("w_https_only"))
    }
}

/// Changing any of these marks every place's weather to be fetched again (what's kept still shows).
pub const REFETCH_KEYS: [&str; 8] = [
    "src_forecast",
    "src_now",
    "src_warnings",
    "src_air",
    "om_model",
    "om_mode",
    "om_key",
    "om_server",
];

// ---------------------------------------------------------------- the radar's choices

/// The radar's settings file (`shared_prefs/plenty_weather_radar.xml`).
pub const RADAR_FILE: &str = "plenty_weather_radar";
/// The ranges a radar picture may have (km).
pub const RANGES: [i64; 4] = [64, 128, 256, 512];
/// The range shown at first.
pub const DEFAULT_KM: i64 = 128;

/// The range and the radar picked for each place.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct RadarPrefs {
    /// The range chosen (64, 128, 256 or 512; anything else reads as 128).
    pub km: Option<i64>,
    /// Radar picks by place id (`radar_<placeId>`): a radar's id.
    pub picks: Vec<(String, String)>,
}

impl RadarPrefs {
    /// From the radar file's values (`km`, `radar_<placeId>`).
    pub fn from_map(values: &Map<String, Value>) -> RadarPrefs {
        let mut r = RadarPrefs::default();
        for (k, v) in values {
            if k == "km" {
                r.km = crate::json::value_i64(v);
            } else if let Some(place) = k.strip_prefix("radar_") {
                if let Some(id) = v.as_str() {
                    if !place.is_empty() && !id.is_empty() {
                        r.picks.push((place.to_string(), id.to_string()));
                    }
                }
            }
        }
        r
    }

    /// The range to show.
    pub fn range(&self) -> i64 {
        self.km.filter(|k| RANGES.contains(k)).unwrap_or(DEFAULT_KM)
    }

    /// Sets the range (only a known one).
    pub fn set_range(&mut self, km: i64) {
        if RANGES.contains(&km) {
            self.km = Some(km);
        }
    }

    /// The radar picked for a place, if any.
    pub fn pick(&self, place: &str) -> Option<&str> {
        self.picks
            .iter()
            .find(|(p, _)| p == place)
            .map(|(_, r)| r.as_str())
    }

    /// Picks a radar for a place (`None`: always the nearest).
    pub fn set_pick(&mut self, place: &str, radar: Option<&str>) {
        self.picks.retain(|(p, _)| p != place);
        if let Some(r) = radar {
            self.picks.push((place.to_string(), r.to_string()));
        }
    }
}

// ---------------------------------------------------------------- the widgets' choices

/// The widgets' file (`shared_prefs/plenty_weather_widgets.xml`): this phone's own, never sent.
pub const WIDGETS_FILE: &str = "plenty_weather_widgets";

/// One widget's choices.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WidgetPrefs {
    /// `first`, `mine` or a place id.
    pub place: String,
    /// `compact` (Now only) or `forecast` (Now and the next 5 days).
    pub style: String,
    /// `style` (Follow Widget style, new widgets), `app`, `dark`, `light` or `clear` (See-through).
    pub background: String,
    /// Show when it was updated.
    pub updated: bool,
}

impl WidgetPrefs {
    /// A new widget's choices: the first place, Now only, Follow Widget style, no updated time.
    pub fn new_widget() -> WidgetPrefs {
        WidgetPrefs {
            place: "first".into(),
            style: "compact".into(),
            background: "style".into(),
            updated: false,
        }
    }

    /// A widget carried over from 0.20.4 (`place_<id>`, `style_<id>`, `bg_<id>`, `updated_<id>`): what it had, and
    /// 0.20.4's defaults (the app colour) for what it didn't.
    pub fn from_map(values: &Map<String, Value>, id: i64) -> Option<WidgetPrefs> {
        let key = |p: &str| format!("{p}_{id}");
        let has = ["place", "style", "bg", "updated"]
            .iter()
            .any(|p| values.contains_key(&key(p)));
        if !has {
            return None;
        }
        let text = |p: &str, d: &str, ok: &[&str]| {
            values
                .get(&key(p))
                .and_then(Value::as_str)
                .filter(|v| ok.is_empty() || ok.contains(v))
                .unwrap_or(d)
                .to_string()
        };
        Some(WidgetPrefs {
            place: text("place", "first", &[]),
            style: text("style", "compact", &["compact", "forecast"]),
            background: text("bg", "app", &["style", "app", "dark", "light", "clear"]),
            updated: values
                .get(&key("updated"))
                .and_then(Value::as_bool)
                .unwrap_or(false),
        })
    }

    /// The widget ids in a widgets file.
    pub fn ids(values: &Map<String, Value>) -> Vec<i64> {
        let mut ids: Vec<i64> = values
            .keys()
            .filter_map(|k| {
                ["place_", "style_", "bg_", "updated_"]
                    .iter()
                    .find_map(|p| k.strip_prefix(p))
                    .and_then(|n| n.parse::<i64>().ok())
            })
            .collect();
        ids.sort_unstable();
        ids.dedup();
        ids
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
    fn defaults_as_0_20_4() {
        let s = Settings::new();
        assert_eq!(s.text("src_forecast"), "bom");
        assert_eq!(s.text("src_air"), "om");
        assert_eq!(s.text("om_model"), "best_match");
        assert_eq!(s.text("om_mode"), "public");
        assert_eq!(s.tiles(), TILES.to_vec());
        assert!(
            s.bool("n_warnings") && s.bool("n_urgent") && s.bool("n_rain") && s.bool("share_today")
        );
        assert_eq!(s.int("n_daily"), -1);
        assert_eq!(s.text("n_places"), "all");
        assert_eq!(s.int("n_every"), 30);
        assert_eq!(s.int("widget_every"), 60);
        assert_eq!(s.int("selected"), 0);
        assert_eq!(s.text("unit_wind"), "");
        assert_eq!(s.open_meteo(), Endpoint::public());
        assert_eq!(s.get("nope"), None);
    }

    #[test]
    fn only_values_weather_can_use() {
        let ok = |k: &str, v: Value| check(k, &v).is_ok();
        assert!(ok("src_forecast", json!("bom")));
        assert!(!ok("src_forecast", json!("off")));
        assert!(ok("src_radar", json!("off")));
        assert!(ok("unit_wind", json!("")));
        assert!(ok("unit_wind", json!("bft")));
        assert!(!ok("unit_wind", json!("furlongs")));
        assert!(ok("tiles", json!("wind,rain,moon")));
        assert!(ok("tiles", json!("")));
        assert!(!ok("tiles", json!("wind,<script>")));
        assert!(ok("om_model", json!("best_match")));
        assert!(!ok("om_model", json!("../../etc")));
        assert!(!ok("n_places", json!("everyone")));
        assert_eq!(check("n_every", &json!(10)), Err(SettingError::OutOfRange));
        assert_eq!(check("n_every", &json!("30")), Err(SettingError::WrongKind));
        assert_eq!(check("n_daily", &json!(390)), Ok(json!(390)));
        assert_eq!(
            check("om_server", &json!("http://x")),
            Err(SettingError::NotAllowed)
        );
        assert_eq!(check("x", &json!(1)), Err(SettingError::Unknown));
        assert_eq!(accept("n_every", &json!(5)), Some(json!(15)));
        assert_eq!(accept("n_every", &json!(99999)), Some(json!(1440)));
        assert_eq!(accept("n_every", &json!(30.5)), None);
        assert_eq!(accept("n_every", &json!(60.0)), Some(json!(60)));
        assert_eq!(accept("n_every", &json!(1e12)), None);
        assert_eq!(accept("n_daily", &json!(2000)), None);
        assert_eq!(accept("n_warnings", &json!("true")), None);
        // every setting with a text value has a rule that takes its own default
        for s in SETTINGS {
            assert!(check(s.key, &s.default_value()).is_ok(), "{}", s.key);
        }
    }

    #[test]
    fn secrets_and_this_phone_never_travel() {
        assert!(is_secret("om_key"));
        assert!(is_secret("om_server"));
        assert!(!is_secret("om_mode"));
        assert!(!is_secret("n_every"));
        let mut s = Settings::new();
        s.set("om_key", &json!("k")).unwrap();
        s.set("om_server", &json!("https://om.example")).unwrap();
        s.set("selected", &json!(2)).unwrap();
        s.set("om_mode", &json!("own")).unwrap();
        s.set("unit_wind", &json!("kn")).unwrap();
        let snap = s.snapshot();
        assert_eq!(
            snap.keys().collect::<Vec<_>>(),
            vec!["om_mode", "unit_wind"]
        );
        assert_eq!(
            s.sync_values().keys().collect::<Vec<_>>(),
            vec!["unit_wind"]
        );
        assert_eq!(s.open_meteo().base, "https://om.example");
        s.reset_all();
        assert_eq!(s.text("om_key"), "k");
        assert_eq!(s.text("unit_wind"), "");
    }

    #[test]
    fn a_file_cant_set_the_key_or_turn_on_a_paid_mode() {
        let incoming = obj(json!({
            "om_key": "stolen", "om_server": "https://evil.example", "om_mode": "own", "selected": 9,
            "src_forecast": "om", "unit_wind": "kn", "n_every": 60, "tiles": "bogus", "was_units_moved_to_format": true
        }));
        let mut s = Settings::new();
        assert_eq!(s.apply(&incoming), 3);
        assert_eq!(
            s.values().clone(),
            obj(json!({"src_forecast": "om", "unit_wind": "kn", "n_every": 60}))
        );
        // om_mode only back to public, and only when that's a change
        let mut paid = Settings::new();
        paid.set("om_mode", &json!("key")).unwrap();
        assert_eq!(paid.apply(&obj(json!({"om_mode": "public"}))), 1);
        assert_eq!(paid.text("om_mode"), "public");
        assert_eq!(Settings::new().apply(&obj(json!({"om_mode": "public"}))), 0);
        // the same again changes nothing
        assert_eq!(s.apply(&incoming), 0);
    }

    #[test]
    fn the_takeover_keeps_this_phones_own() {
        let old = obj(
            json!({"selected": 2, "om_key": "abc", "om_mode": "key", "n_every": 60,
            "was_units_moved_to_format": true, "unit_temp": "f", "tiles": "wind,moon"}),
        );
        let s = Settings::from_map(&old);
        assert_eq!(s.int("selected"), 2);
        assert_eq!(s.text("om_key"), "abc");
        assert_eq!(s.text("om_mode"), "key");
        assert_eq!(s.tiles(), vec!["wind", "moon"]);
        assert!(!s.values().contains_key("was_units_moved_to_format"));
        assert!(!s.values().contains_key("unit_temp"));
    }

    #[test]
    fn stays_on_this_phone_agrees_with_phone_only() {
        let mut said: Vec<&str> = STAYS_PARTS
            .iter()
            .flat_map(|(_, k)| k.iter().copied())
            .collect();
        said.sort_unstable();
        let mut phone = PHONE_ONLY.to_vec();
        phone.sort_unstable();
        assert_eq!(said, phone);
        for k in PHONE_ONLY {
            assert!(find(k).is_some());
            assert!(NOT_SYNCED.contains(&k));
        }
        assert_eq!(
            stays_on_phone_note(),
            "Stays on this phone, never sent: the weather itself and the radar pictures, My location, which place is showing, your Open-Meteo key and server, your widgets and the warnings already told about."
        );
    }

    #[test]
    fn page_words() {
        let c = choices("n_daily", true, false);
        assert_eq!(c.len(), 8);
        assert_eq!(c[0].1, "Off");
        assert_eq!(c[1], (json!(360), "6:00 am".to_string()));
        assert_eq!(choices("om_model", true, false).len(), 10);
        assert_eq!(choices("unit_wind", false, false)[0].1, "From Format: mph");
        assert_eq!(choices("src_now", true, false)[0].1, "Nearest BOM station");
        assert_eq!(
            choices("widget_every", true, false)[4],
            (json!(0), "Only when Weather is opened".to_string())
        );
        assert!(choices("nope", true, false).is_empty());
        for k in [
            "src_forecast",
            "src_radar",
            "src_air",
            "om_mode",
            "unit_pressure",
            "n_places",
            "n_every",
        ] {
            for (v, _) in choices(k, true, true) {
                assert!(check(k, &v).is_ok(), "{k} {v}");
            }
        }
        assert_eq!(key_value(""), "None");
        assert_eq!(key_value("k"), "Added");
        assert_eq!(server_value("https://om.example"), "om.example");
        assert_eq!(server_value(""), "Not set");
        assert_eq!(server_entry("https://"), Ok(String::new()));
        assert_eq!(
            server_entry("http://x"),
            Err("The address must start with https://".into())
        );
        assert_eq!(tile_name("sun"), "Sunrise and sunset");
        assert_eq!(Settings::new().units(true, false).wind, units::KMH);
        let mut s = Settings::new();
        s.values.insert("n_every".into(), json!(3));
        assert_eq!(s.check_every(), 15);
    }

    #[test]
    fn radar_and_widgets() {
        let r = RadarPrefs::from_map(&obj(
            json!({"km": 256, "radar_p1": "19", "radar_": "x", "other": 1}),
        ));
        assert_eq!(r.range(), 256);
        assert_eq!(r.pick("p1"), Some("19"));
        assert_eq!(r.pick("p2"), None);
        let mut r2 = RadarPrefs::from_map(&obj(json!({"km": 100})));
        assert_eq!(r2.range(), 128);
        r2.set_range(77);
        assert_eq!(r2.range(), 128);
        r2.set_range(64);
        r2.set_pick("a", Some("106"));
        r2.set_pick("a", None);
        assert_eq!((r2.range(), r2.pick("a")), (64, None));
        let w = obj(
            json!({"place_12": "mine", "style_12": "forecast", "bg_12": "clear", "updated_12": true, "place_30": "first"}),
        );
        assert_eq!(WidgetPrefs::ids(&w), vec![12, 30]);
        let a = WidgetPrefs::from_map(&w, 12).unwrap();
        assert_eq!(
            (
                a.place.as_str(),
                a.style.as_str(),
                a.background.as_str(),
                a.updated
            ),
            ("mine", "forecast", "clear", true)
        );
        // a carried-over widget with no background keeps 0.20.4's app colour; new ones follow Widget style
        assert_eq!(WidgetPrefs::from_map(&w, 30).unwrap().background, "app");
        assert_eq!(WidgetPrefs::new_widget().background, "style");
        assert_eq!(WidgetPrefs::from_map(&w, 99), None);
    }
}
