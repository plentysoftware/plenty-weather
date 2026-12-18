//! What each tab shows (handover §5), worked out apart from the screen so it's tested here: the top bar's lines,
//! Today, Hourly with its chart, Week, Alerts and Your places. The app turns these into Slint's rows.

use jiff::tz::TimeZone;
use plenty_ui::chart::{self, Chart, Point};
use plenty_ui::region::Region;
use weather::forecast;
use weather::model::{Condition, Day, DaySource, Hour, Weather};
use weather::place::{self, Place};
use weather::screen::{self, Tile};
use weather::settings::{Settings, BOM, OFF};
use weather::units::Units;
use weather::warnings::{self, Level};
use weather::{geo, time};

use crate::keep::Kept;
use crate::{fill, w};

/// How a place's weather is shown: units, the clock, and its time zone.
#[derive(Debug, Clone)]
pub struct Shown {
    /// Units from Format and Weather units.
    pub units: Units,
    /// 24-hour times.
    pub h24: bool,
    /// The place's zone.
    pub tz: TimeZone,
    /// Now (ms).
    pub now: i64,
}

/// The region as the shared settings and the phone say.
pub fn region(k: &Kept, country: &str, phone_24: Option<bool>) -> Region {
    Region::new(k.shared.region.clone(), country, None, phone_24)
}

/// How weather is shown for a place.
pub fn shown(k: &Kept, p: Option<&Place>, region: &Region, now: i64) -> Shown {
    Shown {
        units: k.settings.units(region.metric(), region.fahrenheit()),
        h24: region.use_24_hour(),
        tz: time::zone_or_utc(p.and_then(|p| p.timezone.as_deref())),
        now,
    }
}

/// A condition's picture name (the app's own drawings, `ui/icons/wx_*.svg` and the widgets' drawables).
pub fn picture(c: Condition, night: bool) -> &'static str {
    match c {
        Condition::Clear if night => "wx_moon",
        Condition::Clear => "wx_sun",
        Condition::MostlyClear | Condition::PartlyCloudy if night => "wx_cloud_moon",
        Condition::MostlyClear | Condition::PartlyCloudy => "wx_cloud_sun",
        Condition::Cloudy | Condition::Unknown => "wx_cloud",
        Condition::Fog | Condition::Haze | Condition::Dust => "wx_fog",
        Condition::Wind | Condition::Cyclone => "wx_wind",
        Condition::LightShowers | Condition::Showers => "wx_showers",
        Condition::Rain | Condition::HeavyRain => "wx_rain",
        Condition::Storm | Condition::Hail => "wx_storm",
        Condition::Snow | Condition::Frost => "wx_snow",
    }
}

/// The main screen's top bar.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Top {
    /// The place's name ("Weather" with no places).
    pub title: String,
    /// "My location · 1 of 3", "2 of 3", or the area.
    pub subtitle: String,
    /// The big temperature ("33").
    pub big: String,
    /// "Partly cloudy · feels like 38°".
    pub strong: String,
    /// "High 34° · Low 24° · Updated 8 min ago".
    pub plain: String,
    /// "33° · Partly cloudy · Updated 8 min ago" (the other tabs).
    pub small: String,
    /// What a screen reader says for the lines.
    pub spoken: String,
    /// The picture.
    pub picture: &'static str,
    /// The dots' names (two or more places).
    pub dots: Vec<String>,
    /// The place showing.
    pub dot: usize,
}

/// The top bar for the place showing.
pub fn top(k: &Kept, wx: Option<&Weather>, s: &Shown, updating: bool) -> Top {
    let i = k.showing();
    let Some(p) = k.places.get(i) else {
        return Top {
            title: w("w_app_title"),
            picture: "wx_cloud",
            ..Top::default()
        };
    };
    let mut t = Top {
        title: p.name.clone(),
        subtitle: place::position_line(&k.places, i),
        dots: if k.places.len() > 1 {
            k.places.iter().map(|p| p.name.clone()).collect()
        } else {
            Vec::new()
        },
        dot: i,
        picture: "wx_cloud",
        ..Top::default()
    };
    if let Some(wx) = wx {
        let b = screen::top_bar(wx, &s.units, s.now, updating);
        let n = wx.now.as_ref();
        let code = n
            .map(|n| n.code)
            .filter(|c| *c != Condition::Unknown)
            .or(wx.days.first().map(|d| d.code))
            .unwrap_or_default();
        t.picture = picture(code, n.is_some_and(|n| n.is_night));
        t.spoken = format!("{}°, {}. {}", b.temp, b.line, b.second.replace(" · ", ", "));
        t.big = b.temp;
        t.strong = b.line;
        t.plain = b.second;
        t.small = b.small;
    } else if updating {
        t.plain = w("w_updating");
        t.small = w("w_updating");
        // said whole, never ". Updating…" with nothing before it (the phone click-through, 18 Dec 2026)
        t.spoken = format!("{}. {}", p.name, w("w_updating"));
    }
    t
}

/// A warning card on Today or Alerts.
#[derive(Debug, Clone, PartialEq)]
pub struct Card {
    /// The warning's id.
    pub id: String,
    /// Severe, watch or information.
    pub level: Level,
    /// "STORM" (the level's word goes first when spoken).
    pub tag: String,
    /// The title.
    pub title: String,
    /// "area · until 4:30 pm" (Today), or "Issued … · until …" (Alerts).
    pub line: String,
    /// "Update", "New" (Alerts).
    pub phase: String,
    /// What a screen reader says.
    pub spoken: String,
}

/// An hour in Today's sideways row.
#[derive(Debug, Clone, PartialEq)]
pub struct HourCell {
    /// "Now", "3 pm".
    pub time: String,
    /// The picture.
    pub picture: &'static str,
    /// "31°".
    pub temp: String,
    /// "40%" (from 5%), else "".
    pub chance: String,
    /// What a screen reader says.
    pub spoken: String,
}

/// A day's row (Today's 7 days, Week's 14).
#[derive(Debug, Clone, PartialEq)]
pub struct DayRow {
    /// "Today", "Tue 15".
    pub title: String,
    /// The picture.
    pub picture: &'static str,
    /// "60%" or "".
    pub chance: String,
    /// "24°".
    pub low: String,
    /// "34°".
    pub high: String,
    /// Where the low-to-high bar starts and ends on the week's range (0 to 1).
    pub from: f32,
    /// Where it ends.
    pub to: f32,
    /// Its colour (warm for warm days), 0xRRGGBB.
    pub colour: u32,
    /// The day's words (Week's open day).
    pub words: String,
    /// The facts, in threes (Week's open day): (label, value).
    pub facts: Vec<(String, String)>,
    /// "BOM forecast", "Weather models (Best match)".
    pub source: String,
    /// What a screen reader says.
    pub spoken: String,
}

/// The rain in the next hour.
#[derive(Debug, Clone, PartialEq)]
pub struct NextHour {
    /// "No rain in the next hour", "Raining now", "Rain from about 3:40 pm".
    pub title: String,
    /// Five columns, 0 to 1.
    pub bars: Vec<f32>,
    /// "Now", "+30 min", "+60 min".
    pub labels: Vec<String>,
    /// What a screen reader says.
    pub spoken: String,
}

/// Today.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Today {
    /// Up to 3 warning cards.
    pub warnings: Vec<Card>,
    /// "Today: …".
    pub words: Option<String>,
    /// "Fire danger: Moderate" (when its tile is off).
    pub fire: Option<String>,
    /// The next hour.
    pub next_hour: Option<NextHour>,
    /// The next 24 hours.
    pub hours: Vec<HourCell>,
    /// The next 7 days.
    pub days: Vec<DayRow>,
    /// The tiles.
    pub tiles: Vec<Tile>,
    /// "Couldn't reach … just now…".
    pub problems: Option<String>,
    /// The credits.
    pub credits: Vec<String>,
}

fn hour_label(h: &Hour, first: bool, s: &Shown) -> String {
    if first {
        w("w_hour_now")
    } else {
        time::hour(h.at, &s.tz, s.h24)
    }
}

/// The hours from now (the hour now first).
pub fn hours_from_now(wx: &Weather, now: i64) -> Vec<&Hour> {
    wx.hours.iter().filter(|h| h.at + 3_600_000 > now).collect()
}

/// A day's colour on the range bar: cool to warm by its high.
pub fn warmth(high_c: Option<f64>) -> u32 {
    match high_c {
        Some(t) if t >= 35.0 => 0xE5533B,
        Some(t) if t >= 28.0 => 0xF08A3B,
        Some(t) if t >= 20.0 => 0xF5B82E,
        Some(t) if t >= 12.0 => 0x8CC6A0,
        Some(_) => 0x4A90E2,
        None => 0x9AA4B2,
    }
}

fn day_row(d: &Day, first: bool, range: (f64, f64), s: &Shown, model: &str) -> DayRow {
    let u = &s.units;
    let title = if first {
        w("w_day_today")
    } else {
        time::weekday(d.date, &s.tz, false)
    };
    let (from, to) = chart::range(
        d.min_c.unwrap_or(range.0),
        d.max_c.unwrap_or(range.1),
        range.0,
        range.1,
    );
    let words = d
        .text
        .clone()
        .or_else(|| d.short.clone())
        .unwrap_or_default();
    let mut facts: Vec<(String, String)> = Vec::new();
    let rain = u.rain_range(d.rain_min_mm, d.rain_max_mm);
    facts.push((
        w("wa_fact_rain"),
        if rain.is_empty() {
            w("w_tile_rain_none")
        } else {
            rain
        },
    ));
    facts.push((
        w("wa_fact_chance"),
        d.rain_chance
            .map_or_else(|| w("w_no_value"), |c| format!("{c}%")),
    ));
    if let Some(kmh) = d.wind_kmh {
        let dir = d.wind_from.map(geo::compass).unwrap_or_default();
        facts.push((
            w("wa_fact_wind"),
            format!("{} {dir}", u.wind(Some(kmh))).trim().to_string(),
        ));
    }
    if let Some(uv) = d.uv_max {
        facts.push((
            w("wa_fact_uv"),
            format!(
                "{} · {}",
                weather::json::round(uv),
                screen::uv_words(Some(uv))
            ),
        ));
    }
    match (d.humidity_min, d.humidity_max) {
        (Some(a), Some(b)) if a != b => facts.push((w("wa_fact_humidity"), format!("{a}–{b}%"))),
        (Some(a), _) | (None, Some(a)) => facts.push((w("wa_fact_humidity"), format!("{a}%"))),
        _ => {}
    }
    if let (Some(r), Some(set)) = (d.sunrise, d.sunset) {
        facts.push((
            w("wa_fact_sun"),
            format!(
                "{} – {}",
                time::time(r, &s.tz, s.h24),
                time::time(set, &s.tz, s.h24)
            ),
        ));
    }
    if let Some(f) = d.fire_danger.as_ref() {
        facts.push((w("wa_fact_fire"), f.clone()));
    }
    let source = match d.source {
        DaySource::Bom => w("w_day_source_bom"),
        DaySource::Models => fill("w_day_source_models", &[model]),
    };
    let chance = screen::chance(d.rain_chance);
    let spoken = format!(
        "{title}: {}. {} {}, {} {}{}",
        d.code.words(false),
        w("wa_fact_low"),
        u.temp(d.min_c),
        w("wa_fact_high"),
        u.temp(d.max_c),
        if chance.is_empty() {
            String::new()
        } else {
            format!(", {} {chance}", w("wa_fact_chance").to_lowercase())
        }
    );
    DayRow {
        title,
        picture: picture(d.code, false),
        chance,
        low: u.temp(d.min_c),
        high: u.temp(d.max_c),
        from,
        to,
        colour: warmth(d.max_c),
        words,
        facts,
        source,
        spoken,
    }
}

fn model_name(s: &Settings) -> String {
    weather::openmeteo::model_name(&s.text("om_model"))
}

/// Today's page for the place showing.
pub fn today(k: &Kept, wx: &Weather, s: &Shown) -> Today {
    let u = &s.units;
    let tiles_on = k.settings.tiles();
    let fire_tile = tiles_on.contains(&"fire");
    let (words, fire) = wx
        .days
        .first()
        .map(|d| screen::day_words(d, fire_tile))
        .unwrap_or((None, None));
    let next_hour = screen::next_hour(wx, s.now, &s.tz, s.h24).map(|n| {
        let texts: Vec<String> = wx
            .next_hour
            .iter()
            .filter(|q| q.at >= s.now - 15 * 60_000)
            .take(5)
            .map(|q| {
                if q.rain_mm >= 0.1 {
                    u.rain(Some(q.rain_mm))
                } else {
                    w("wa_none")
                }
            })
            .collect();
        let labels = [
            "w_hour_now",
            "wa_plus_15",
            "w_nh_plus_30",
            "wa_plus_45",
            "w_nh_plus_60",
        ]
        .map(w);
        let label_refs: Vec<&str> = labels.iter().map(String::as_str).collect();
        let text_refs: Vec<&str> = texts.iter().map(String::as_str).collect();
        NextHour {
            spoken: chart::columns_spoken(
                &format!("{}, {}", w("w_next_hour"), n.title),
                label_refs.get(..text_refs.len()).unwrap_or(&label_refs),
                &text_refs,
            ),
            title: n.title,
            bars: n.bars.iter().map(|b| *b as f32).collect(),
            labels: n.labels.to_vec(),
        }
    });
    let hours: Vec<HourCell> = hours_from_now(wx, s.now)
        .into_iter()
        .take(24)
        .enumerate()
        .map(|(i, h)| {
            let time = hour_label(h, i == 0, s);
            let chance = screen::chance(h.rain_chance);
            HourCell {
                spoken: format!(
                    "{time}: {}, {}{}",
                    u.temp(h.temp_c),
                    h.code.words(h.is_night),
                    if chance.is_empty() {
                        String::new()
                    } else {
                        format!(", {chance}")
                    }
                ),
                time,
                picture: picture(h.code, h.is_night),
                temp: u.temp(h.temp_c),
                chance,
            }
        })
        .collect();
    let seven: Vec<Day> = wx.days.iter().take(7).cloned().collect();
    let range = screen::week_range(&seven);
    let model = model_name(&k.settings);
    let days = seven
        .iter()
        .enumerate()
        .map(|(i, d)| day_row(d, i == 0, range, s, &model))
        .collect();
    let warnings = wx
        .warnings
        .iter()
        .take(warnings::TODAY_MAX)
        .map(|x| {
            let c = warnings::card(x, &s.tz, s.h24);
            Card {
                id: x.id.clone(),
                level: c.level,
                spoken: format!(
                    "{}: {}. {}. {}",
                    c.level.words(),
                    c.title,
                    c.line,
                    w("wa_opens_alerts")
                ),
                tag: c.tag,
                title: c.title,
                line: c.line,
                phase: String::new(),
            }
        })
        .collect();
    Today {
        warnings,
        words,
        fire,
        next_hour,
        hours,
        days,
        tiles: screen::tiles(&tiles_on, wx, u, s.now, &s.tz, s.h24),
        problems: forecast::problems_line(wx),
        credits: wx.credits.clone(),
    }
}

/// An hour in Hourly's list.
#[derive(Debug, Clone, PartialEq)]
pub struct HourRow {
    /// "Tuesday 15 December" before the first hour of each new day.
    pub day: String,
    /// "Now", "3 pm".
    pub time: String,
    /// The picture.
    pub picture: &'static str,
    /// "31°".
    pub temp: String,
    /// "40%".
    pub chance: String,
    /// "0.4 mm · 26 km/h NE · UV 9 · 62%".
    pub line: String,
    /// What a screen reader says.
    pub spoken: String,
}

/// Hourly's chips, in order.
pub const CHIPS: [&str; 5] = [
    "w_hourly_chip_temp",
    "w_hourly_chip_wind",
    "w_hourly_chip_uv",
    "w_hourly_chip_humidity",
    "w_hourly_chip_feels",
];

/// Hourly's 48 hours.
pub fn hourly(wx: &Weather, s: &Shown) -> Vec<HourRow> {
    let u = &s.units;
    let mut last_day = String::new();
    hours_from_now(wx, s.now)
        .into_iter()
        .take(48)
        .enumerate()
        .map(|(i, h)| {
            let long = time::weekday(h.at, &s.tz, true);
            let day = if i > 0 && long != last_day {
                long.clone()
            } else {
                String::new()
            };
            last_day = long;
            let time = hour_label(h, i == 0, s);
            let line = screen::hour_line(h, u);
            let chance = screen::chance(h.rain_chance);
            HourRow {
                spoken: format!(
                    "{time}: {}, {}{}. {line}",
                    u.temp(h.temp_c),
                    h.code.words(h.is_night),
                    if chance.is_empty() {
                        String::new()
                    } else {
                        format!(", {} {chance}", w("wa_fact_chance").to_lowercase())
                    }
                ),
                day,
                time,
                picture: picture(h.code, h.is_night),
                temp: u.temp(h.temp_c),
                chance,
                line,
            }
        })
        .collect()
}

/// Hourly's chart for a chip (0 temperature and rain … 4 feels like), 48 hours.
pub fn chart(wx: &Weather, s: &Shown, chip: usize) -> Chart {
    let u = &s.units;
    let mut last_day = None;
    let points: Vec<Point> = hours_from_now(wx, s.now)
        .into_iter()
        .take(48)
        .enumerate()
        .map(|(i, h)| {
            let label = hour_label(h, i == 0, s);
            let when = format!("{label} {}", time::weekday(h.at, &s.tz, true));
            let (value, text) = match chip {
                1 => (
                    h.wind_kmh.map(|v| unit_number(&u.wind(Some(v)))),
                    u.wind(h.wind_kmh),
                ),
                2 => (
                    h.uv,
                    h.uv.map_or_else(|| w("w_no_value"), |v| weather::json::round(v).to_string()),
                ),
                3 => (
                    h.humidity.map(|v| v as f64),
                    h.humidity
                        .map_or_else(|| w("w_no_value"), |v| format!("{v}%")),
                ),
                4 => (u.temp_value(h.feels_c).map(|v| v as f64), u.temp(h.feels_c)),
                _ => (u.temp_value(h.temp_c).map(|v| v as f64), u.temp(h.temp_c)),
            };
            let mut p = Point::new(&label, &when, value, &text);
            if chip == 0 {
                let c = h.rain_chance.unwrap_or(0);
                p = p.with_bar(c as f64, &format!("{c}%"));
            }
            let day = time::civil(h.at, &s.tz).map(|d| d.date());
            if i > 0 && day != last_day {
                p = p.with_day(&time::weekday(h.at, &s.tz, false));
            }
            last_day = day;
            p
        })
        .collect();
    let name = w(CHIPS.get(chip).copied().unwrap_or("w_hourly_chip_temp"));
    let name = if chip == 0 { w("wa_temperature") } else { name };
    let bar = if chip == 0 {
        w("wa_chance_of_rain")
    } else {
        String::new()
    };
    Chart::new(&name, &bar, points)
}

fn unit_number(text: &str) -> f64 {
    text.split(|c: char| !(c.is_ascii_digit() || c == '.'))
        .find(|t| !t.is_empty())
        .and_then(|t| t.parse().ok())
        .unwrap_or(0.0)
}

/// Week's 14 days.
pub fn week(k: &Kept, wx: &Weather, s: &Shown) -> (Vec<DayRow>, Option<String>) {
    let days: Vec<Day> = wx.days.iter().take(14).cloned().collect();
    let range = screen::week_range(&days);
    let model = model_name(&k.settings);
    let rows = days
        .iter()
        .enumerate()
        .map(|(i, d)| day_row(d, i == 0, range, s, &model))
        .collect();
    let foot = days.iter().any(|d| d.source == DaySource::Models).then(|| {
        if days.iter().any(|d| d.source == DaySource::Bom) {
            fill("w_week_note_model", &[&model])
        } else {
            fill("w_day_source_models", &[&model])
        }
    });
    (rows, foot)
}

/// Alerts.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Alerts {
    /// "2 active for Bohle Plains · from BOM".
    pub count: String,
    /// A card per warning.
    pub cards: Vec<Card>,
    /// None: (title, words); off or outside Australia: ("", words).
    pub empty: Option<(String, String)>,
    /// "Warnings for your places, …".
    pub summary: String,
}

/// The Alerts tab for the place showing.
pub fn alerts(k: &Kept, p: &Place, wx: Option<&Weather>, s: &Shown) -> Alerts {
    let summary = weather::notify::summary(&k.settings);
    let on = k.settings.text("src_warnings") == BOM && p.in_australia();
    if !on {
        return Alerts {
            empty: Some((String::new(), w("w_no_warnings_source"))),
            summary,
            ..Alerts::default()
        };
    }
    let list = wx.map(|x| x.warnings.clone()).unwrap_or_default();
    // the Bureau's warnings didn't come: never a false all-clear (Held for Declan; the suggestion built, 18 Dec 2026)
    let unreached = weather::forecast::Source::BomWarnings.words();
    if list.is_empty() && wx.is_some_and(|x| x.problems.contains(&unreached)) {
        return Alerts {
            empty: Some((w("wa_warnings_unreached"), w("wa_warnings_unreached_text"))),
            summary,
            ..Alerts::default()
        };
    }
    if list.is_empty() {
        return Alerts {
            empty: Some((w("w_no_warnings"), w("w_no_warnings_text"))),
            summary,
            ..Alerts::default()
        };
    }
    let cards = list
        .iter()
        .map(|x| {
            let c = warnings::card(x, &s.tz, s.h24);
            let line = warnings::issued_line(x, &s.tz, s.h24);
            Card {
                id: x.id.clone(),
                level: c.level,
                spoken: format!("{}: {}. {}", c.level.words(), x.title, line),
                tag: c.tag,
                title: x.title.clone(),
                line,
                phase: warnings::phase_words(x).unwrap_or_default(),
            }
        })
        .collect();
    Alerts {
        count: warnings::count_line(list.len(), &p.name),
        cards,
        empty: None,
        summary,
    }
}

/// One of Your places' rows: (id, name, line, the last weather kept: picture and temperature).
pub type PlaceRow = (String, String, String, Option<(&'static str, String)>);

/// Your places' rows.
pub fn place_rows(k: &Kept, region: &Region, now: i64) -> Vec<PlaceRow> {
    k.places
        .iter()
        .map(|p| {
            let wx = crate::fetch::kept_weather(k, p, now);
            let s = shown(k, Some(p), region, now);
            let last = wx.map(|wx| {
                let n = wx.now.as_ref();
                let code = n
                    .map(|n| n.code)
                    .filter(|c| *c != Condition::Unknown)
                    .or(wx.days.first().map(|d| d.code))
                    .unwrap_or_default();
                (
                    picture(code, n.is_some_and(|n| n.is_night)),
                    s.units.temp(
                        n.and_then(|n| n.temp_c)
                            .or_else(|| wx.days.first().and_then(|d| d.max_c)),
                    ),
                )
            });
            (p.id.clone(), p.name.clone(), crate::places::line(p), last)
        })
        .collect()
}

/// Whether the radar applies at all (for the bottom bar's words and the tile).
pub fn radar_off(s: &Settings) -> bool {
    s.text("src_radar") == OFF
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fake::{vector, MONDAY};
    use weather::forecast::Raw;

    fn kept() -> (Kept, Weather) {
        let mut k = Kept::default();
        let mut p = Place::new("b", "Bohle Plains", "QLD 4817", -19.31, 146.73);
        p.geohash = Some("rk864uf".into());
        p.timezone = Some("Australia/Brisbane".into());
        k.places.push(p.clone());
        k.places
            .push(Place::new("c", "Cairns", "QLD", -16.92, 145.77));
        let raw = Raw {
            bom_obs: Some(vector("bom-rk864u-observations.json")),
            bom_daily: Some(vector("bom-rk864u-forecasts-daily.json")),
            bom_hourly: Some(vector("bom-rk864u-forecasts-hourly.json")),
            bom_warnings: Some(vector("bom-rk864u-warnings.json")),
            om: Some(vector("om-forecast-bohle-plains.json")),
            air: Some(vector("om-air-bohle-plains.json")),
            fetched_at: MONDAY,
            problems: vec![],
        };
        let wx = forecast::combine(&p, &raw, &k.settings, MONDAY);
        (k, wx)
    }

    #[test]
    fn every_tab_has_its_words() {
        let (k, wx) = kept();
        let r = region(&k, "AU", Some(false));
        // the vectors' own day, so their hours are "now"
        let now = wx.hours.first().map_or(MONDAY, |h| h.at + 60_000);
        let s = shown(&k, k.place(), &r, now);
        let t = top(&k, Some(&wx), &s, false);
        assert_eq!(t.title, "Bohle Plains");
        assert_eq!(t.dots.len(), 2);
        assert!(
            t.plain.contains("Updated") || t.plain.contains("High"),
            "{}",
            t.plain
        );
        let today = today(&k, &wx, &s);
        assert!(!today.hours.is_empty());
        assert_eq!(today.hours[0].time, "Now");
        assert!(today.days.len() <= 7 && !today.days.is_empty());
        assert_eq!(today.days[0].title, "Today");
        assert!(!today.tiles.is_empty());
        assert!(!today.credits.is_empty());
        let rows = hourly(&wx, &s);
        assert!(rows.len() <= 48 && rows.len() > 24);
        assert!(rows.iter().any(|r| !r.day.is_empty()), "a new day's label");
        for chip in 0..5 {
            let c = chart(&wx, &s, chip);
            assert!(!chart::draw(&c).spoken.is_empty());
        }
        let (days, _foot) = week(&k, &wx, &s);
        assert!(days.len() > 7);
        assert!(days[0].facts.len() >= 2);
        let a = alerts(&k, &k.places[0], Some(&wx), &s);
        assert!(a.empty.is_some() || a.count.contains("Bohle Plains"));
        let london = Place::new("l", "London", "", 51.5, -0.12);
        assert_eq!(
            alerts(&k, &london, None, &s).empty.map(|e| e.1),
            Some(w("w_no_warnings_source"))
        );
        assert_eq!(top(&Kept::default(), None, &s, false).title, "Weather");
    }

    #[test]
    fn pictures_and_warmth() {
        assert_eq!(picture(Condition::Clear, true), "wx_moon");
        assert_eq!(picture(Condition::Storm, false), "wx_storm");
        assert_eq!(warmth(Some(36.0)), 0xE5533B);
        assert_eq!(unit_number("26 km/h"), 26.0);
    }
}
