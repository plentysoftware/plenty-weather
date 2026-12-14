//! When Weather tells people things (0.20.4's `AlertWorker` and `Notify`): the four channels (ids unchanged, so
//! people's Android choices carry over), new or renewed BOM warnings told once per issue, rain about to start once
//! per wet spell, the daily forecast at its time, what's been told forgotten after 10 days, and the words and
//! buttons of each notification. The background check itself runs through Plenty Core's background work.
//!
//! Quiet hours are Android's Do Not Disturb: Weather has none of its own. Only emergencies (see
//! [`crate::warnings::is_emergency`]) go on the channel that may sound through it, and only while
//! "Emergencies get through Do Not Disturb" is on and Android allows it.

use serde_json::{Map, Value};

use crate::model::{Day, Warning, Weather};
use crate::place::Place;
use crate::settings::Settings;
use crate::units::Units;
use crate::warnings::is_emergency;
use crate::words::{fill, w};

/// The seen file (`shared_prefs/plenty_weather_seen.xml`): key → when it was told (ms).
pub const SEEN_FILE: &str = "plenty_weather_seen";
/// What was told is forgotten after this (ms).
pub const FORGET_MS: i64 = 10 * 86_400_000;
/// Rain isn't told again until it's been dry this long (ms).
pub const DRY_SPELL_MS: i64 = 3 * 3_600_000;
/// Rain is "about to start" when a 15-minute step in the next 45 minutes has this much (mm).
pub const RAIN_MM: f64 = 0.2;
/// How far ahead "soon" looks (ms).
pub const SOON_MS: i64 = 45 * 60_000;
/// The daily forecast may still go this long after its time (minutes), if the check was late.
pub const DAILY_WINDOW_MIN: i64 = 180;
/// The background work's name.
pub const WORK_NAME: &str = "plenty_weather_alerts";

/// A notification channel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Channel {
    /// `weather_urgent`: emergencies, high, may sound through Do Not Disturb.
    Urgent,
    /// `weather_warnings`: high.
    Warnings,
    /// `weather_rain`: default.
    Rain,
    /// `weather_daily`: low.
    Daily,
}

/// How loud a channel is (Android's importance).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Importance {
    /// High.
    High,
    /// Default.
    Default,
    /// Low.
    Low,
}

impl Channel {
    /// The four, in Settings' order.
    pub const ALL: [Channel; 4] = [
        Channel::Urgent,
        Channel::Warnings,
        Channel::Rain,
        Channel::Daily,
    ];

    /// Its id (unchanged from 0.20.4).
    pub fn id(self) -> &'static str {
        match self {
            Channel::Urgent => "weather_urgent",
            Channel::Warnings => "weather_warnings",
            Channel::Rain => "weather_rain",
            Channel::Daily => "weather_daily",
        }
    }

    /// Its name.
    pub fn name(self) -> String {
        w(match self {
            Channel::Urgent => "w_n_channel_urgent",
            Channel::Warnings => "w_n_channel_warnings",
            Channel::Rain => "w_n_channel_rain",
            Channel::Daily => "w_n_channel_daily",
        })
    }

    /// Its description.
    pub fn description(self) -> String {
        w(match self {
            Channel::Urgent => "w_n_channel_urgent_desc",
            Channel::Warnings => "w_n_channel_warnings_desc",
            Channel::Rain => "w_n_channel_rain_desc",
            Channel::Daily => "w_n_channel_daily_desc",
        })
    }

    /// How loud.
    pub fn importance(self) -> Importance {
        match self {
            Channel::Urgent | Channel::Warnings => Importance::High,
            Channel::Rain => Importance::Default,
            Channel::Daily => Importance::Low,
        }
    }

    /// Whether it sounds through Do Not Disturb (only Urgent, while `n_urgent` is on).
    pub fn bypass_dnd(self, s: &Settings) -> bool {
        self == Channel::Urgent && s.bool("n_urgent")
    }
}

/// A button on a notification (new in the rewrite).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Button {
    /// "Read the warning": Alerts at that place, with that warning open.
    ReadWarning,
    /// "Open radar": Radar at that place.
    OpenRadar,
}

impl Button {
    /// Its words.
    pub fn words(self) -> String {
        w(match self {
            Button::ReadWarning => "w_n_read_warning",
            Button::OpenRadar => "w_n_open_radar",
        })
    }

    /// The tab it opens.
    pub fn tab(self) -> &'static str {
        match self {
            Button::ReadWarning => "alerts",
            Button::OpenRadar => "radar",
        }
    }
}

/// A notification to post.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Notice {
    /// Its channel.
    pub channel: Channel,
    /// A stable number for it (so a renewal replaces it).
    pub key: String,
    /// The title.
    pub title: String,
    /// The text.
    pub text: String,
    /// The long text when opened.
    pub big_text: String,
    /// The tab a tap opens (`alerts`, `today`).
    pub tab: &'static str,
    /// The place it opens at.
    pub place_id: String,
    /// The warning to open, for Read the warning.
    pub warning_id: Option<String>,
    /// Its buttons.
    pub buttons: Vec<Button>,
    /// An alarm-like notification (emergencies), else a status one.
    pub alarm: bool,
}

/// A warning's notification: title BOM's short title, text "Bohle Plains: <full title>".
pub fn warning_notice(place: &Place, x: &Warning) -> Notice {
    let urgent = is_emergency(x);
    let text = fill("w_n_warning_text", &[&place.name, &x.title]);
    Notice {
        channel: if urgent {
            Channel::Urgent
        } else {
            Channel::Warnings
        },
        key: format!("{}{}", place.id, x.id),
        title: x.short.clone(),
        text: text.clone(),
        big_text: text,
        tab: "alerts",
        place_id: place.id.clone(),
        warning_id: Some(x.id.clone()),
        buttons: vec![Button::ReadWarning, Button::OpenRadar],
        alarm: urgent,
    }
}

/// Rain soon: "Rain soon at Bohle Plains" · "Rain is expected from about 3:40 pm.", with Open radar.
pub fn rain_notice(place: &Place, at_words: &str) -> Notice {
    let text = fill("w_n_rain_text", &[at_words]);
    Notice {
        channel: Channel::Rain,
        key: format!("rain{}", place.id),
        title: fill("w_n_rain_title", &[&place.name]),
        text: text.clone(),
        big_text: text,
        tab: "today",
        place_id: place.id.clone(),
        warning_id: None,
        buttons: vec![Button::OpenRadar],
        alarm: false,
    }
}

/// The daily forecast: "Today at Bohle Plains" · the day's words joined with " · " (short text or the condition,
/// "24° to 34°", "60% chance of rain" from 10%); opened, BOM's written outlook.
pub fn daily_notice(place: &Place, d: &Day, u: &Units) -> Notice {
    let mut words = vec![
        d.short.clone().unwrap_or_else(|| d.code.words(false)),
        fill("w_n_daily_range", &[&u.temp(d.min_c), &u.temp(d.max_c)]),
    ];
    if let Some(c) = d.rain_chance.filter(|c| *c >= 10) {
        words.push(fill("w_n_daily_rain", &[&c.to_string()]));
    }
    let text = words.join(" · ");
    Notice {
        channel: Channel::Daily,
        key: format!("daily{}", place.id),
        title: fill("w_n_daily_title", &[&place.name]),
        big_text: d.text.clone().unwrap_or_else(|| text.clone()),
        text,
        tab: "today",
        place_id: place.id.clone(),
        warning_id: None,
        buttons: Vec::new(),
        alarm: false,
    }
}

/// What's been told: key → when (ms), as 0.20.4's seen file.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Seen {
    told: Vec<(String, i64)>,
}

impl Seen {
    /// Nothing told.
    pub fn new() -> Self {
        Seen::default()
    }

    /// From the seen file's values (the takeover carries it, so the update doesn't tell a warning twice).
    pub fn from_map(values: &Map<String, Value>) -> Seen {
        Seen {
            told: values
                .iter()
                .filter_map(|(k, v)| crate::json::value_i64(v).map(|t| (k.clone(), t)))
                .collect(),
        }
    }

    /// As a file's values.
    pub fn to_map(&self) -> Map<String, Value> {
        self.told
            .iter()
            .map(|(k, t)| (k.clone(), Value::from(*t)))
            .collect()
    }

    /// When a key was told.
    pub fn get(&self, key: &str) -> Option<i64> {
        self.told.iter().find(|(k, _)| k == key).map(|(_, t)| *t)
    }

    /// Marks a key told at `at`.
    pub fn put(&mut self, key: &str, at: i64) {
        self.told.retain(|(k, _)| k != key);
        self.told.push((key.to_string(), at));
    }

    /// Forgets what was told more than 10 days ago.
    pub fn forget_old(&mut self, now: i64) {
        self.told.retain(|(_, t)| *t >= now - FORGET_MS);
    }
}

/// A warning's seen key: told once per issue (a renewal with new words has a new issue time, and is told again).
pub fn warning_key(place_id: &str, x: &Warning) -> String {
    format!("{place_id}|{}|{}", x.id, x.issued.unwrap_or(0))
}

/// The daily forecast's seen key for a day ("daily|2026-348": the year and the day of the year).
pub fn daily_key(day: jiff::civil::Date) -> String {
    format!("daily|{}-{}", day.year(), day.day_of_year())
}

/// The places checked: all, or only the first (`n_places`).
pub fn places_to_check<'a>(places: &'a [Place], s: &Settings) -> &'a [Place] {
    if s.text("n_places") == "first" {
        places.get(..1).unwrap_or_default()
    } else {
        places
    }
}

/// Whether the background check runs at all, and how often (minutes, at least 15): `None` when warnings, rain and
/// the daily forecast are all off.
pub fn schedule(s: &Settings) -> Option<i64> {
    if !s.bool("n_warnings") && !s.bool("n_rain") && s.int("n_daily") < 0 {
        None
    } else {
        Some(s.check_every().max(15))
    }
}

/// One place's check (its weather just fetched): what to tell, marking it told. `index` is the place's place in
/// the list (the daily forecast is for the first only); `minutes_now` and `today` are the phone's local clock.
#[allow(clippy::too_many_arguments)]
pub fn check_place(
    place: &Place,
    index: usize,
    wx: &Weather,
    s: &Settings,
    seen: &mut Seen,
    now: i64,
    minutes_now: i64,
    today: jiff::civil::Date,
    u: &Units,
    time_words: &dyn Fn(i64) -> String,
) -> Vec<Notice> {
    let mut out = Vec::new();
    if s.bool("n_warnings") {
        for x in &wx.warnings {
            let key = warning_key(&place.id, x);
            if seen.get(&key).is_none() {
                seen.put(&key, now);
                out.push(warning_notice(place, x));
            }
        }
    }
    if s.bool("n_rain") {
        let soon = wx
            .next_hour
            .iter()
            .find(|q| q.at > now && q.at < now + SOON_MS && q.rain_mm >= RAIN_MM);
        let raining_now = wx
            .next_hour
            .iter()
            .any(|q| q.at >= now - 15 * 60_000 && q.at <= now && q.rain_mm >= RAIN_MM);
        let key = format!("rain|{}", place.id);
        let last = seen.get(&key).unwrap_or(0);
        if let (Some(q), false) = (soon, raining_now) {
            if now - last > DRY_SPELL_MS {
                seen.put(&key, now);
                out.push(rain_notice(place, &time_words(q.at)));
            }
        } else if raining_now {
            seen.put(&key, now);
        }
    }
    let daily = s.int("n_daily");
    if index == 0 && daily >= 0 {
        let key = daily_key(today);
        if minutes_now >= daily
            && minutes_now < daily + DAILY_WINDOW_MIN
            && seen.get(&key).is_none()
        {
            seen.put(&key, now);
            if let Some(d) = wx.days.first() {
                out.push(daily_notice(place, d, u));
            }
        }
    }
    out
}

/// The Alerts tab's "Notify me about" summary.
pub fn summary(s: &Settings) -> String {
    let mut parts: Vec<String> = Vec::new();
    if s.bool("n_warnings") {
        parts.push(w(if s.text("n_places") == "first" {
            "w_sum_first"
        } else {
            "w_sum_places"
        }));
        if s.bool("n_urgent") {
            parts.push(w("w_sum_urgent"));
        }
    }
    if s.bool("n_rain") {
        parts.push(w("w_sum_rain"));
    }
    if s.int("n_daily") >= 0 {
        parts.push(w("w_sum_daily"));
    }
    if parts.is_empty() {
        return w("w_sum_nothing");
    }
    let mut text = parts.join(", ");
    if let Some(first) = text.get(..1) {
        text = first.to_uppercase() + text.get(1..).unwrap_or_default();
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Condition, DaySource, Quarter};
    use serde_json::json;

    fn place() -> Place {
        Place::new("p", "Bohle Plains", "QLD", -19.31, 146.73)
    }

    fn storm() -> Warning {
        Warning {
            id: "w1".into(),
            title: "Severe Thunderstorm Warning for Townsville".into(),
            short: "Severe Thunderstorm Warning".into(),
            kind: "storm".into(),
            level: "major".into(),
            issued: Some(100),
            ..Warning::default()
        }
    }

    fn day() -> Day {
        Day {
            date: 0,
            min_c: Some(24.0),
            max_c: Some(33.0),
            rain_chance: Some(60),
            rain_min_mm: None,
            rain_max_mm: None,
            uv_max: None,
            wind_kmh: None,
            wind_from: None,
            humidity_min: None,
            humidity_max: None,
            sunrise: None,
            sunset: None,
            code: Condition::Storm,
            short: Some("Storms.".into()),
            text: Some("Hot and humid. Storms likely.".into()),
            source: DaySource::Bom,
            sun_protect_from: None,
            sun_protect_to: None,
            fire_danger: None,
        }
    }

    #[test]
    fn channels() {
        let ids: Vec<&str> = Channel::ALL.iter().map(|c| c.id()).collect();
        assert_eq!(
            ids,
            vec![
                "weather_urgent",
                "weather_warnings",
                "weather_rain",
                "weather_daily"
            ]
        );
        assert_eq!(Channel::Urgent.name(), "Emergency warnings");
        assert_eq!(Channel::Daily.importance(), Importance::Low);
        assert_eq!(Channel::Rain.importance(), Importance::Default);
        assert!(Channel::Urgent.bypass_dnd(&Settings::new()));
        assert!(!Channel::Warnings.bypass_dnd(&Settings::new()));
        let mut off = Settings::new();
        off.set("n_urgent", &json!(false)).unwrap();
        assert!(!Channel::Urgent.bypass_dnd(&off));
        assert!(Channel::Rain.description().starts_with("When rain"));
    }

    #[test]
    fn words_and_buttons() {
        let n = warning_notice(&place(), &storm());
        assert_eq!(n.channel, Channel::Urgent);
        assert_eq!(n.title, "Severe Thunderstorm Warning");
        assert_eq!(
            n.text,
            "Bohle Plains: Severe Thunderstorm Warning for Townsville"
        );
        assert_eq!(n.buttons, vec![Button::ReadWarning, Button::OpenRadar]);
        assert_eq!(n.tab, "alerts");
        assert!(n.alarm);
        let minor = Warning {
            level: "minor".into(),
            ..storm()
        };
        assert_eq!(warning_notice(&place(), &minor).channel, Channel::Warnings);
        let r = rain_notice(&place(), "3:40 pm");
        assert_eq!(
            (r.title.as_str(), r.text.as_str()),
            (
                "Rain soon at Bohle Plains",
                "Rain is expected from about 3:40 pm."
            )
        );
        assert_eq!(r.buttons, vec![Button::OpenRadar]);
        assert_eq!(Button::OpenRadar.words(), "Open radar");
        assert_eq!(Button::ReadWarning.tab(), "alerts");
        let d = daily_notice(&place(), &day(), &Units::default());
        assert_eq!(d.title, "Today at Bohle Plains");
        assert_eq!(d.text, "Storms. · 24° to 33° · 60% chance of rain");
        assert_eq!(d.big_text, "Hot and humid. Storms likely.");
        assert!(d.buttons.is_empty());
        let dry = Day {
            rain_chance: Some(5),
            short: None,
            text: None,
            ..day()
        };
        let dn = daily_notice(&place(), &dry, &Units::default());
        assert_eq!(dn.text, "Storms · 24° to 33°");
        assert_eq!(dn.big_text, dn.text);
    }

    #[test]
    fn told_once_per_issue() {
        let s = Settings::new();
        let mut seen = Seen::new();
        let mut wx = Weather {
            warnings: vec![storm()],
            ..Weather::default()
        };
        let today = jiff::civil::date(2026, 12, 14);
        let tw = |_: i64| "3:40 pm".to_string();
        let u = Units::default();
        assert_eq!(
            check_place(&place(), 0, &wx, &s, &mut seen, 1000, 600, today, &u, &tw).len(),
            1
        );
        assert!(check_place(&place(), 0, &wx, &s, &mut seen, 2000, 600, today, &u, &tw).is_empty());
        // renewed with new words: a new issue time, told again
        wx.warnings[0].issued = Some(200);
        assert_eq!(
            check_place(&place(), 0, &wx, &s, &mut seen, 3000, 600, today, &u, &tw).len(),
            1
        );
        assert_eq!(seen.get("p|w1|200"), Some(3000));
        seen.forget_old(3000 + FORGET_MS + 1);
        assert_eq!(seen.get("p|w1|200"), None);
    }

    #[test]
    fn rain_once_per_wet_spell() {
        let s = Settings::new();
        let mut seen = Seen::new();
        let today = jiff::civil::date(2026, 12, 14);
        let u = Units::default();
        let tw = |_: i64| "3:40 pm".to_string();
        let now = 10 * 3_600_000;
        let q = |m: i64, mm: f64| Quarter {
            at: now + m * 60_000,
            rain_mm: mm,
        };
        let soon = Weather {
            next_hour: vec![q(0, 0.0), q(30, 0.6)],
            ..Weather::default()
        };
        let n = check_place(&place(), 1, &soon, &s, &mut seen, now, 600, today, &u, &tw);
        assert_eq!(n.len(), 1);
        assert_eq!(n[0].channel, Channel::Rain);
        // not again within the spell; raining now keeps the spell going
        assert!(check_place(
            &place(),
            1,
            &soon,
            &s,
            &mut seen,
            now + 60_000,
            600,
            today,
            &u,
            &tw
        )
        .is_empty());
        let wet = Weather {
            next_hour: vec![Quarter {
                at: now + 2 * 3_600_000,
                rain_mm: 1.0,
            }],
            ..Weather::default()
        };
        assert!(check_place(
            &place(),
            1,
            &wet,
            &s,
            &mut seen,
            now + 2 * 3_600_000,
            600,
            today,
            &u,
            &tw
        )
        .is_empty());
        assert_eq!(seen.get("rain|p"), Some(now + 2 * 3_600_000));
        // three dry hours later it can be told again
        let later = now + 5 * 3_600_000 + 1;
        let soon_later = Weather {
            next_hour: vec![Quarter {
                at: later + 15 * 60_000,
                rain_mm: 0.2,
            }],
            ..Weather::default()
        };
        assert_eq!(
            check_place(
                &place(),
                1,
                &soon_later,
                &s,
                &mut seen,
                later,
                600,
                today,
                &u,
                &tw
            )
            .len(),
            1
        );
        let light = Weather {
            next_hour: vec![Quarter {
                at: later + 15 * 60_000,
                rain_mm: 0.1,
            }],
            ..Weather::default()
        };
        let mut fresh = Seen::new();
        assert!(check_place(
            &place(),
            1,
            &light,
            &s,
            &mut fresh,
            later,
            600,
            today,
            &u,
            &tw
        )
        .is_empty());
    }

    #[test]
    fn the_daily_forecast_at_its_time() {
        let mut s = Settings::new();
        s.set("n_daily", &json!(390)).unwrap();
        s.set("n_rain", &json!(false)).unwrap();
        let wx = Weather {
            days: vec![day()],
            ..Weather::default()
        };
        let today = jiff::civil::date(2026, 12, 14);
        let u = Units::default();
        let tw = |_: i64| String::new();
        let mut seen = Seen::new();
        assert!(check_place(&place(), 0, &wx, &s, &mut seen, 0, 389, today, &u, &tw).is_empty());
        assert!(check_place(&place(), 1, &wx, &s, &mut seen, 0, 400, today, &u, &tw).is_empty());
        assert_eq!(
            check_place(&place(), 0, &wx, &s, &mut seen, 0, 400, today, &u, &tw).len(),
            1
        );
        assert!(check_place(&place(), 0, &wx, &s, &mut seen, 0, 401, today, &u, &tw).is_empty());
        assert_eq!(seen.get("daily|2026-348"), Some(0));
        let mut late = Seen::new();
        assert!(check_place(
            &place(),
            0,
            &wx,
            &s,
            &mut late,
            0,
            390 + 180,
            today,
            &u,
            &tw
        )
        .is_empty());
    }

    #[test]
    fn schedule_places_and_summary() {
        let mut s = Settings::new();
        assert_eq!(schedule(&s), Some(30));
        s.set("n_every", &json!(15)).unwrap();
        assert_eq!(schedule(&s), Some(15));
        for k in ["n_warnings", "n_rain"] {
            s.set(k, &json!(false)).unwrap();
        }
        assert_eq!(schedule(&s), None);
        assert_eq!(summary(&s), "Nothing: notifications are off");
        s.set("n_daily", &json!(390)).unwrap();
        assert_eq!(schedule(&s), Some(15));
        let all = Settings::new();
        assert_eq!(
            summary(&all),
            "Warnings for your places, emergencies get through Do Not Disturb, rain starting soon"
        );
        let list = vec![place(), Place::new("b", "Cairns", "", -16.9, 145.7)];
        assert_eq!(places_to_check(&list, &all).len(), 2);
        let mut first = Settings::new();
        first.set("n_places", &json!("first")).unwrap();
        assert_eq!(places_to_check(&list, &first).len(), 1);
        assert!(places_to_check(&[], &first).is_empty());
        let mut seen = Seen::new();
        seen.put("a", 5);
        let back = Seen::from_map(&seen.to_map());
        assert_eq!(back.get("a"), Some(5));
        assert_eq!(daily_key(jiff::civil::date(2027, 1, 2)), "daily|2027-2");
    }
}
