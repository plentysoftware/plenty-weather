//! What the main screen says, worked out apart from the screen (0.20.4's `MainActivity` and `Words.kt` rules): the
//! top bar's lines, the next hour, the Today tiles (title, value, meter, line), the categories for UV, air quality
//! and pollen, and the moon worked out from the date.

use jiff::tz::TimeZone;

use crate::geo;
use crate::json::round;
use crate::model::{Day, Hour, Weather};
use crate::time;
use crate::units::Units;
use crate::words::{fill, w};

/// UV words: Low, Moderate, High, Very high, Extreme ("" for none).
pub fn uv_words(index: Option<f64>) -> String {
    match index {
        None => String::new(),
        Some(i) if i < 3.0 => w("w_uv_low"),
        Some(i) if i < 6.0 => w("w_uv_moderate"),
        Some(i) if i < 8.0 => w("w_uv_high"),
        Some(i) if i < 11.0 => w("w_uv_very_high"),
        Some(_) => w("w_uv_extreme"),
    }
}

/// US AQI words ("" for none).
pub fn air_words(index: Option<i64>) -> String {
    match index {
        None => String::new(),
        Some(i) if i <= 50 => w("w_air_good"),
        Some(i) if i <= 100 => w("w_air_moderate"),
        Some(i) if i <= 150 => w("w_air_some"),
        Some(i) if i <= 200 => w("w_air_unhealthy"),
        Some(i) if i <= 300 => w("w_air_very_unhealthy"),
        Some(_) => w("w_air_hazardous"),
    }
}

/// Pollen words for grains per m³ ("–" for none).
pub fn pollen_words(grains: Option<f64>) -> String {
    match grains {
        None => w("w_pollen_none"),
        Some(g) if g < 10.0 => w("w_pollen_low"),
        Some(g) if g < 50.0 => w("w_pollen_moderate"),
        Some(g) if g < 200.0 => w("w_pollen_high"),
        Some(_) => w("w_pollen_very_high"),
    }
}

/// The moon's age: 0 new … 0.5 full … 1 new again (days since a known new moon over the synodic month).
pub fn moon_age(at: i64) -> f64 {
    let synodic = 29.530588853;
    let known_new = 947_182_440_000.0; // 2000-01-06 18:14 UTC
    let days = (at as f64 - known_new) / 86_400_000.0;
    let p = days / synodic;
    p - p.floor()
}

/// The phase's name.
pub fn moon_name(age: f64) -> String {
    w(if !(0.03..=0.97).contains(&age) {
        "w_moon_new"
    } else if age < 0.22 {
        "w_moon_waxing_crescent"
    } else if age < 0.28 {
        "w_moon_first_quarter"
    } else if age < 0.47 {
        "w_moon_waxing_gibbous"
    } else if age < 0.53 {
        "w_moon_full"
    } else if age < 0.72 {
        "w_moon_waning_gibbous"
    } else if age < 0.78 {
        "w_moon_last_quarter"
    } else {
        "w_moon_waning_crescent"
    })
}

/// How much of the moon is lit, 0–100.
pub fn moon_lit(age: f64) -> i64 {
    ((1.0 - (age * 2.0 * std::f64::consts::PI).cos()) / 2.0 * 100.0) as i64
}

/// The big top bar's lines on Today.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TopBar {
    /// "33" (no degree sign), or "–".
    pub temp: String,
    /// "Partly cloudy · feels like 38°".
    pub line: String,
    /// "High 34° · Low 24° · Updated 8 min ago" ("Updating…" while new weather is on its way).
    pub second: String,
    /// The small bar on the other tabs: "33° · Partly cloudy · Updated 8 min ago".
    pub small: String,
}

/// When the weather was measured or fetched, for "Updated …".
pub fn updated_at(wx: &Weather) -> i64 {
    wx.now
        .as_ref()
        .and_then(|n| n.observed_at)
        .filter(|t| *t > 0)
        .unwrap_or(wx.fetched_at)
}

/// The top bar's words.
pub fn top_bar(wx: &Weather, u: &Units, now: i64, updating: bool) -> TopBar {
    let n = wx.now.as_ref();
    let today = wx.days.first();
    let code = n
        .map(|n| n.code)
        .filter(|c| *c != crate::model::Condition::Unknown)
        .or(today.map(|d| d.code))
        .unwrap_or_default();
    let cond = code.words(n.is_some_and(|n| n.is_night));
    let feels = n
        .and_then(|n| n.feels_c)
        .map(|f| fill("w_feels_like", &[&u.temp(Some(f))]));
    let line = match feels {
        Some(f) => format!("{cond} · {f}"),
        None => cond.clone(),
    };
    let updated = if updating {
        w("w_updating")
    } else {
        time::ago(updated_at(wx), now)
    };
    let mut second: Vec<String> = Vec::new();
    if let Some(h) = today.and_then(|d| d.max_c) {
        second.push(fill("w_high", &[&u.temp(Some(h))]));
    }
    if let Some(l) = today.and_then(|d| d.min_c) {
        second.push(fill("w_low", &[&u.temp(Some(l))]));
    }
    second.push(updated.clone());
    let temp_c = n.and_then(|n| n.temp_c);
    TopBar {
        temp: u.temp_number(temp_c),
        line,
        second: second.join(" · "),
        small: format!("{} · {cond} · {updated}", u.temp(temp_c)),
    }
}

/// "Today: " and the day's words, and "Fire danger: Moderate" under it when the Fire danger tile is off.
pub fn day_words(day: &Day, fire_tile_on: bool) -> (Option<String>, Option<String>) {
    let text = day
        .text
        .clone()
        .or_else(|| day.short.clone())
        .map(|t| fill("w_today_words", &[&t]));
    let fire = if fire_tile_on {
        None
    } else {
        day.fire_danger.as_ref().map(|f| fill("w_fire_line", &[f]))
    };
    (text, fire)
}

/// The next hour card.
#[derive(Debug, Clone, PartialEq)]
pub struct NextHour {
    /// "No rain in the next hour", "Raining now" or "Rain from about 3:40 pm".
    pub title: String,
    /// The five 15-minute steps' bars, 0 to 1 of the tallest (at least 1 mm).
    pub bars: Vec<f64>,
    /// The labels under them: "Now", "+30 min", "+60 min".
    pub labels: [String; 3],
}

/// The next hour, from the 15-minute steps (none when there are none from 15 minutes ago on).
pub fn next_hour(wx: &Weather, now: i64, tz: &TimeZone, h24: bool) -> Option<NextHour> {
    let q: Vec<_> = wx
        .next_hour
        .iter()
        .filter(|q| q.at >= now - 15 * 60_000)
        .take(5)
        .collect();
    if q.is_empty() {
        return None;
    }
    let first = q.iter().find(|q| q.rain_mm >= 0.1);
    let title = match first {
        None => w("w_nh_none"),
        Some(f) if f.at <= now + 5 * 60_000 => w("w_nh_now"),
        Some(f) => fill("w_nh_from", &[&time::time(f.at, tz, h24)]),
    };
    let max = q.iter().map(|q| q.rain_mm).fold(1.0_f64, f64::max);
    Some(NextHour {
        title,
        bars: q
            .iter()
            .map(|q| (q.rain_mm / max).clamp(0.0, 1.0))
            .collect(),
        labels: [w("w_hour_now"), w("w_nh_plus_30"), w("w_nh_plus_60")],
    })
}

/// A chance of rain as shown in the rows: "40%" from 5%, else nothing.
pub fn chance(c: Option<i64>) -> String {
    let c = c.unwrap_or(0);
    if c >= 5 {
        format!("{c}%")
    } else {
        String::new()
    }
}

/// Hourly's muted line: the rain amount when 0.1 mm or more, then wind and direction, then UV (from 1), then
/// humidity ("0.4 mm · 26 km/h NE · UV 9 · 62%").
pub fn hour_line(h: &Hour, u: &Units) -> String {
    let mut parts: Vec<String> = Vec::new();
    if let Some(mm) = h.rain_mm.filter(|m| *m >= 0.1) {
        parts.push(u.rain(Some(mm)));
    }
    if let Some(wd) = h.wind_kmh {
        let dir = h.wind_from.map(geo::compass).unwrap_or_default();
        parts.push(format!("{} {dir}", u.wind(Some(wd))).trim().to_string());
    }
    if let Some(uv) = h.uv.filter(|v| *v >= 1.0) {
        parts.push(format!("UV {}", round(uv)));
    }
    if let Some(hum) = h.humidity {
        parts.push(format!("{hum}%"));
    }
    parts.join(" · ")
}

/// The week's range for the low-to-high bars: the lowest low and highest high of the days shown (0 and 1 when
/// none).
pub fn week_range(days: &[Day]) -> (f64, f64) {
    let lo = days
        .iter()
        .filter_map(|d| d.min_c)
        .fold(f64::INFINITY, f64::min);
    let hi = days
        .iter()
        .filter_map(|d| d.max_c)
        .fold(f64::NEG_INFINITY, f64::max);
    (
        if lo.is_finite() { lo } else { 0.0 },
        if hi.is_finite() { hi } else { 1.0 },
    )
}

/// A Today tile.
#[derive(Debug, Clone, PartialEq)]
pub struct Tile {
    /// Its id ("wind").
    pub id: &'static str,
    /// "Wind"
    pub title: String,
    /// "22 km/h NE"
    pub value: String,
    /// The thin meter, 0 to 1.
    pub fill: f64,
    /// "Gusts 35 km/h" ("" for none).
    pub line: String,
}

impl Tile {
    /// Spoken: "Wind: 22 km/h NE. Gusts 35 km/h".
    pub fn spoken(&self) -> String {
        format!("{}: {}. {}", self.title, self.value, self.line)
    }
}

fn tile(id: &'static str, value: String, line: String, fill: f64) -> Option<Tile> {
    Some(Tile {
        id,
        title: crate::settings::tile_name(id),
        value,
        fill: if fill.is_nan() {
            0.0
        } else {
            fill.clamp(0.0, 1.0)
        },
        line,
    })
}

/// One tile, or `None` when no source has that for this place (it's left out, not shown empty).
pub fn tile_for(
    id: &str,
    wx: &Weather,
    u: &Units,
    now: i64,
    tz: &TimeZone,
    h24: bool,
) -> Option<Tile> {
    let n = wx.now.as_ref();
    let d = wx.days.first();
    match id {
        "wind" => {
            let n = n?;
            let kmh = n.wind_kmh?;
            let dir = n
                .wind_point
                .clone()
                .or_else(|| n.wind_from.map(|f| geo::compass(f).to_string()))
                .unwrap_or_default();
            tile(
                "wind",
                format!("{} {dir}", u.wind(Some(kmh))).trim().to_string(),
                n.gust_kmh
                    .map(|g| fill("w_tile_gusts", &[&u.wind(Some(g))]))
                    .unwrap_or_default(),
                kmh / 80.0,
            )
        }
        "rain" => {
            let d = d?;
            let range = u.rain_range(d.rain_min_mm, d.rain_max_mm);
            let mut line: Vec<String> = Vec::new();
            if let Some(c) = d.rain_chance {
                line.push(fill("w_tile_rain_chance", &[&c.to_string()]));
            }
            if let Some(r) = n.and_then(|n| n.rain_since_9am_mm) {
                line.push(fill("w_tile_rain_since", &[&u.rain(Some(r))]));
            }
            tile(
                "rain",
                if range.is_empty() {
                    w("w_tile_rain_none")
                } else {
                    range
                },
                line.join(" · "),
                d.rain_chance.unwrap_or(0) as f64 / 100.0,
            )
        }
        "air" => {
            let a = wx.air.as_ref()?;
            let i = a.index?;
            tile(
                "air",
                format!("{i} · {}", air_words(Some(i))),
                a.pm25
                    .map(|p| fill("w_tile_pm25", &[&round(p).to_string()]))
                    .unwrap_or_default(),
                i as f64 / 200.0,
            )
        }
        "humidity" => {
            let n = n?;
            let h = n.humidity?;
            tile(
                "humidity",
                format!("{h}%"),
                n.dew_point_c
                    .map(|dp| fill("w_tile_dew", &[&u.temp(Some(dp))]))
                    .unwrap_or_default(),
                h as f64 / 100.0,
            )
        }
        "uv" => {
            let d = d?;
            let uv = d.uv_max?;
            let protect = match (d.sun_protect_from, d.sun_protect_to) {
                (Some(a), Some(b)) => fill(
                    "w_tile_protect",
                    &[&time::time(a, tz, h24), &time::time(b, tz, h24)],
                ),
                _ => String::new(),
            };
            tile(
                "uv",
                format!("{} · {}", round(uv), uv_words(Some(uv))),
                protect,
                uv / 12.0,
            )
        }
        "visibility" => {
            let v = n?.visibility_km?;
            let words = if v >= 10.0 {
                "w_tile_vis_clear"
            } else if v >= 4.0 {
                "w_tile_vis_haze"
            } else {
                "w_tile_vis_poor"
            };
            tile("visibility", u.distance(Some(v)), w(words), v / 10.0)
        }
        "pressure" => {
            let p = n?.pressure_hpa?;
            tile(
                "pressure",
                u.pressure(Some(p)),
                String::new(),
                (p - 980.0) / 60.0,
            )
        }
        "feels" => {
            let n = n?;
            let f = n.feels_c?;
            let diff = f - n.temp_c.unwrap_or(f);
            let words = if diff > 2.0 {
                "w_tile_warmer"
            } else if diff < -2.0 {
                "w_tile_cooler"
            } else {
                "w_tile_same"
            };
            tile("feels", u.temp(Some(f)), w(words), (f + 5.0) / 50.0)
        }
        "sun" => {
            let d = d?;
            let (rise, set) = (d.sunrise?, d.sunset?);
            let hours = (set - rise) as f64 / 3_600_000.0;
            let whole = hours as i64;
            let mins = round((hours % 1.0) * 60.0);
            tile(
                "sun",
                time::time(set, tz, h24),
                fill(
                    "w_tile_sunrise",
                    &[
                        &time::time(rise, tz, h24),
                        &whole.to_string(),
                        &mins.to_string(),
                    ],
                ),
                if set > rise {
                    (now - rise) as f64 / (set - rise) as f64
                } else {
                    0.0
                },
            )
        }
        "moon" => {
            let age = moon_age(now);
            let lit = moon_lit(age);
            tile(
                "moon",
                moon_name(age),
                fill("w_tile_lit", &[&lit.to_string()]),
                lit as f64 / 100.0,
            )
        }
        "fire" => {
            let f = d?.fire_danger.clone()?;
            let level = match f.to_lowercase().as_str() {
                "catastrophic" => 1.0,
                "extreme" => 0.85,
                "high" => 0.55,
                "moderate" => 0.3,
                _ => 0.1,
            };
            tile("fire", f, w("w_tile_from_bom"), level)
        }
        "pollen" => {
            let a = wx.air.as_ref()?;
            let (g, t) = (a.pollen_grass, a.pollen_tree);
            if g.is_none() && t.is_none() {
                return None;
            }
            let worst = [g, t, a.pollen_weed]
                .iter()
                .flatten()
                .copied()
                .fold(None, |m: Option<f64>, v| Some(m.map_or(v, |m| m.max(v))));
            let gt = [g, t].iter().flatten().copied().fold(0.0_f64, f64::max);
            tile(
                "pollen",
                pollen_words(worst),
                fill("w_tile_pollen_line", &[&pollen_words(g), &pollen_words(t)]),
                gt / 200.0,
            )
        }
        _ => None,
    }
}

/// The tiles to show, in the order of Settings › Today screen, those with nothing left out.
pub fn tiles(
    order: &[&str],
    wx: &Weather,
    u: &Units,
    now: i64,
    tz: &TimeZone,
    h24: bool,
) -> Vec<Tile> {
    order
        .iter()
        .filter_map(|id| tile_for(id, wx, u, now, tz, h24))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Air, Condition, DaySource, Now, Quarter};
    use crate::time::{instant, zone};

    fn day() -> Day {
        Day {
            date: 0,
            min_c: Some(24.0),
            max_c: Some(34.0),
            rain_chance: Some(60),
            rain_min_mm: Some(1.0),
            rain_max_mm: Some(5.0),
            uv_max: Some(13.2),
            wind_kmh: None,
            wind_from: None,
            humidity_min: None,
            humidity_max: None,
            sunrise: instant("2026-12-13T19:39:00Z"),
            sunset: instant("2026-12-14T08:52:00Z"),
            code: Condition::Storm,
            short: Some("Storms.".into()),
            text: Some("Hot and humid.".into()),
            source: DaySource::Bom,
            sun_protect_from: instant("2026-12-13T22:10:00Z"),
            sun_protect_to: instant("2026-12-14T06:40:00Z"),
            fire_danger: Some("Moderate".into()),
        }
    }

    fn wx() -> Weather {
        Weather {
            now: Some(Now {
                temp_c: Some(33.2),
                feels_c: Some(38.0),
                humidity: Some(68),
                dew_point_c: Some(26.0),
                wind_kmh: Some(22.0),
                gust_kmh: Some(35.0),
                wind_point: Some("NE".into()),
                pressure_hpa: Some(1009.0),
                visibility_km: Some(24.0),
                rain_since_9am_mm: Some(0.4),
                code: Condition::PartlyCloudy,
                observed_at: Some(1000),
                ..Now::default()
            }),
            days: vec![day()],
            air: Some(Air {
                index: Some(18),
                pm25: Some(6.2),
                ..Air::default()
            }),
            fetched_at: 500,
            ..Weather::default()
        }
    }

    #[test]
    fn categories_and_moon() {
        assert_eq!(uv_words(Some(11.2)), "Extreme");
        assert_eq!(uv_words(Some(1.0)), "Low");
        assert_eq!(uv_words(None), "");
        assert_eq!(air_words(Some(22)), "Good");
        assert_eq!(air_words(Some(400)), "Hazardous");
        assert_eq!(pollen_words(Some(60.0)), "High");
        assert_eq!(pollen_words(None), "–");
        // a known full moon: 2026-12-24 01:28 UTC
        let age = moon_age(instant("2026-12-24T01:28:00Z").unwrap());
        assert_eq!(moon_name(age), "Full moon");
        assert!(moon_lit(age) > 95);
        assert_eq!(moon_name(0.0), "New moon");
        assert_eq!(moon_name(0.75), "Last quarter");
    }

    #[test]
    fn the_top_bar() {
        let u = Units::default();
        let t = top_bar(&wx(), &u, 1000 + 8 * 60_000, false);
        assert_eq!(t.temp, "33");
        assert_eq!(t.line, "Partly cloudy · feels like 38°");
        assert_eq!(t.second, "High 34° · Low 24° · Updated 8 min ago");
        assert_eq!(t.small, "33° · Partly cloudy · Updated 8 min ago");
        assert!(top_bar(&wx(), &u, 0, true).second.ends_with("Updating…"));
        let (text, fire) = day_words(&day(), false);
        assert_eq!(text.as_deref(), Some("Today: Hot and humid."));
        assert_eq!(fire.as_deref(), Some("Fire danger: Moderate"));
        assert_eq!(day_words(&day(), true).1, None);
    }

    #[test]
    fn the_next_hour() {
        let tz = zone("Australia/Brisbane").unwrap();
        let now = instant("2026-12-14T05:00:00Z").unwrap();
        let q = |m: i64, mm: f64| Quarter {
            at: now + m * 60_000,
            rain_mm: mm,
        };
        let mut w = Weather {
            next_hour: vec![q(-30, 3.0), q(0, 0.0), q(15, 0.0), q(30, 0.0), q(45, 0.0)],
            ..Weather::default()
        };
        assert_eq!(
            next_hour(&w, now, &tz, false).unwrap().title,
            "No rain in the next hour"
        );
        w.next_hour = vec![
            q(0, 0.0),
            q(15, 0.0),
            q(30, 0.6),
            q(45, 2.0),
            q(60, 1.0),
            q(75, 9.0),
        ];
        let nh = next_hour(&w, now, &tz, false).unwrap();
        assert_eq!(nh.title, "Rain from about 3:30 pm");
        assert_eq!(nh.bars, vec![0.0, 0.0, 0.3, 1.0, 0.5]);
        assert_eq!(nh.labels[1], "+30 min");
        w.next_hour = vec![q(0, 0.2)];
        assert_eq!(next_hour(&w, now, &tz, true).unwrap().title, "Raining now");
        assert_eq!(next_hour(&Weather::default(), now, &tz, true), None);
    }

    #[test]
    fn rows() {
        let u = Units::default();
        assert_eq!(chance(Some(40)), "40%");
        assert_eq!(chance(Some(4)), "");
        let h = Hour {
            at: 0,
            temp_c: Some(30.0),
            feels_c: None,
            rain_chance: Some(40),
            rain_mm: Some(0.4),
            wind_kmh: Some(26.0),
            gust_kmh: None,
            wind_from: Some(45.0),
            humidity: Some(62),
            uv: Some(9.0),
            code: Condition::Showers,
            is_night: false,
        };
        assert_eq!(hour_line(&h, &u), "0.4 mm · 26 km/h NE · UV 9 · 62%");
        let dry = Hour {
            rain_mm: Some(0.0),
            uv: Some(0.4),
            ..h
        };
        assert_eq!(hour_line(&dry, &u), "26 km/h NE · 62%");
        assert_eq!(week_range(&[day()]), (24.0, 34.0));
        assert_eq!(week_range(&[]), (0.0, 1.0));
    }

    #[test]
    fn the_tiles() {
        let tz = zone("Australia/Brisbane").unwrap();
        let u = Units::default();
        let now = instant("2026-12-14T02:00:00Z").unwrap();
        let all = tiles(&crate::settings::TILES, &wx(), &u, now, &tz, false);
        let ids: Vec<&str> = all.iter().map(|t| t.id).collect();
        // no pollen (outside Europe)
        assert_eq!(
            ids,
            vec![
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
                "fire"
            ]
        );
        let get = |id: &str| all.iter().find(|t| t.id == id).unwrap().clone();
        assert_eq!(
            (get("wind").value, get("wind").line),
            ("22 km/h NE".into(), "Gusts 35 km/h".into())
        );
        assert_eq!(
            (get("rain").value, get("rain").line),
            (
                "1–5 mm".into(),
                "60% chance today · 0.4 mm since 9 am".into()
            )
        );
        assert_eq!(
            (get("air").value, get("air").line),
            ("18 · Good".into(), "PM2.5 6 µg/m³".into())
        );
        assert_eq!(
            (get("humidity").value, get("humidity").line),
            ("68%".into(), "Dew point 26°".into())
        );
        assert_eq!(
            (get("uv").value, get("uv").line),
            ("13 · Extreme".into(), "Protect 8:10 am–4:40 pm".into())
        );
        assert_eq!(
            (get("visibility").value, get("visibility").line),
            ("10+ km".into(), "Clear".into())
        );
        assert_eq!(get("pressure").value, "1009 hPa");
        assert_eq!(
            (get("feels").value, get("feels").line),
            ("38°".into(), "Humidity makes it warmer".into())
        );
        assert_eq!(
            (get("sun").value, get("sun").line),
            (
                "6:52 pm".into(),
                "Sunrise 5:39 am · 13 h 13 min of light".into()
            )
        );
        assert_eq!(
            (get("fire").value, get("fire").line, get("fire").fill),
            ("Moderate".into(), "From BOM".into(), 0.3)
        );
        assert_eq!(get("wind").spoken(), "Wind: 22 km/h NE. Gusts 35 km/h");
        assert!(all.iter().all(|t| (0.0..=1.0).contains(&t.fill)));
        let mut europe = wx();
        europe.air = Some(Air {
            pollen_grass: Some(60.0),
            pollen_tree: Some(3.0),
            ..Air::default()
        });
        let p = tile_for("pollen", &europe, &u, now, &tz, false).unwrap();
        assert_eq!(
            (p.value.as_str(), p.line.as_str()),
            ("High", "Grass High · trees Low")
        );
        assert!(tile_for("air", &europe, &u, now, &tz, false).is_none());
        assert!(tile_for("nope", &europe, &u, now, &tz, false).is_none());
        assert!(tiles(
            &crate::settings::TILES,
            &Weather::default(),
            &u,
            now,
            &tz,
            false
        )
        .iter()
        .all(|t| t.id == "moon"));
    }
}
