//! Putting the sources together (0.20.4's `WeatherRepo`): which requests a place needs, each source's last answer
//! kept on the phone (`files/weather/<id>.json`), and the forecast made from them.
//!
//! Rules kept from 0.20.4:
//! - every source a place needs is asked side by side; a failed one keeps its last answer, and the screen says
//!   which part is old; if nothing came back and nothing was kept, nothing is saved, so the next open tries again;
//! - weather fresher than 10 minutes isn't fetched again unless pulled;
//! - BOM's station for what it measures, the models for the rest; BOM's 7 days, then the models' days to 14; the
//!   next hour from Open-Meteo's 15-minute steps; air quality and pollen from Open-Meteo's air service.

use serde_json::{Map, Value};

use crate::json::{opt_i64, opt_text, to_android};
use crate::model::{Condition, Day, Weather};
use crate::place::Place;
use crate::settings::{Settings, BOM, OM};
use crate::time::{start_of_day, zone};
use crate::words::{fill, w};
use crate::{bom, openmeteo};

/// Weather this fresh isn't fetched again unless asked (pull to refresh), ms.
pub const FRESH_MS: i64 = 10 * 60_000;
/// The most bytes taken from one answer.
pub const MAX_ANSWER_BYTES: usize = 4 * 1024 * 1024;
/// The connect limit for each request, seconds.
pub const CONNECT_SECONDS: u64 = 6;
/// The limit on each whole request, seconds.
pub const CALL_SECONDS: u64 = 15;
/// After nothing came: try once more by itself after this, ms.
pub const RETRY_MS: i64 = 20_000;

/// One kind of answer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Source {
    /// BOM's observations.
    BomObs,
    /// BOM's daily forecast.
    BomDaily,
    /// BOM's hourly forecast.
    BomHourly,
    /// BOM's warnings.
    BomWarnings,
    /// Open-Meteo's forecast.
    Om,
    /// Open-Meteo's air quality.
    Air,
}

impl Source {
    /// All of them, in 0.20.4's order.
    pub const ALL: [Source; 6] = [
        Source::BomObs,
        Source::BomDaily,
        Source::BomHourly,
        Source::BomWarnings,
        Source::Om,
        Source::Air,
    ];

    /// Its key in the kept answers.
    pub fn key(self) -> &'static str {
        match self {
            Source::BomObs => "bomObs",
            Source::BomDaily => "bomDaily",
            Source::BomHourly => "bomHourly",
            Source::BomWarnings => "bomWarnings",
            Source::Om => "om",
            Source::Air => "air",
        }
    }

    /// Its words in the problems line ("Couldn't reach BOM forecast, air quality just now…").
    pub fn words(self) -> String {
        w(match self {
            Source::BomObs => "w_src_bom_observations",
            Source::BomDaily => "w_src_bom_forecast",
            Source::BomHourly => "w_src_bom_hourly",
            Source::BomWarnings => "w_src_bom_warnings",
            Source::Om => "w_src_open_meteo",
            Source::Air => "w_src_air_quality",
        })
    }
}

/// One request to make.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Request {
    /// What it fetches.
    pub source: Source,
    /// Where (always https).
    pub url: String,
}

/// Whether a place is asked of BOM: in Australia, with BOM chosen for the forecast, now or warnings.
pub fn uses_bom(place: &Place, s: &Settings) -> bool {
    place.in_australia()
        && (s.text("src_forecast") == BOM
            || s.text("src_now") == BOM
            || s.text("src_warnings") == BOM)
}

/// BOM's place for the point is looked up once and kept with the place: the address to ask, when it's needed.
pub fn lookup_url(place: &Place, s: &Settings) -> Option<String> {
    if uses_bom(place, s) && place.geohash.is_none() {
        Some(bom::nearest_url(place.lat, place.lon))
    } else {
        None
    }
}

/// The geohash a place keeps after the look-up: BOM's nearest place, else the point's own (7 characters).
pub fn geohash_from_lookup(place: &Place, answer: Option<&str>) -> String {
    answer
        .and_then(|a| bom::parse_search(a).into_iter().next())
        .map(|f| f.geohash)
        .unwrap_or_else(|| bom::fallback_geohash(place.lat, place.lon))
}

/// The requests for a place (its geohash already known when BOM is used), all to be made side by side.
pub fn requests(place: &Place, s: &Settings) -> Vec<Request> {
    let e = s.open_meteo();
    let mut out = vec![Request {
        source: Source::Om,
        url: openmeteo::forecast_url(&e, place.lat, place.lon, &s.text("om_model")),
    }];
    if s.text("src_air") == OM {
        out.push(Request {
            source: Source::Air,
            url: openmeteo::air_url(&e, place.lat, place.lon),
        });
    }
    if uses_bom(place, s) {
        let gh = place
            .geohash
            .clone()
            .unwrap_or_else(|| bom::fallback_geohash(place.lat, place.lon));
        if s.text("src_now") == BOM {
            out.push(Request {
                source: Source::BomObs,
                url: bom::observations_url(&gh),
            });
        }
        if s.text("src_forecast") == BOM {
            out.push(Request {
                source: Source::BomDaily,
                url: bom::daily_url(&gh),
            });
            out.push(Request {
                source: Source::BomHourly,
                url: bom::hourly_url(&gh),
            });
        }
        if s.text("src_warnings") == BOM {
            out.push(Request {
                source: Source::BomWarnings,
                url: bom::warnings_url(&gh),
            });
        }
    }
    out
}

/// Whether an answer is kept: only real JSON objects, and no bigger than 4 MB.
pub fn accept_answer(text: &str) -> bool {
    text.len() <= MAX_ANSWER_BYTES
        && matches!(serde_json::from_str::<Value>(text), Ok(Value::Object(_)))
}

/// The answers kept for one place.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Raw {
    /// BOM's observations.
    pub bom_obs: Option<String>,
    /// BOM's daily forecast.
    pub bom_daily: Option<String>,
    /// BOM's hourly forecast.
    pub bom_hourly: Option<String>,
    /// BOM's warnings.
    pub bom_warnings: Option<String>,
    /// Open-Meteo's forecast.
    pub om: Option<String>,
    /// Open-Meteo's air quality.
    pub air: Option<String>,
    /// When it came in (ms; 0 never, 1 "fetch again").
    pub fetched_at: i64,
    /// What failed this time (words). Not kept in the file.
    pub problems: Vec<String>,
}

impl Raw {
    fn get(&self, s: Source) -> Option<&String> {
        match s {
            Source::BomObs => self.bom_obs.as_ref(),
            Source::BomDaily => self.bom_daily.as_ref(),
            Source::BomHourly => self.bom_hourly.as_ref(),
            Source::BomWarnings => self.bom_warnings.as_ref(),
            Source::Om => self.om.as_ref(),
            Source::Air => self.air.as_ref(),
        }
    }

    fn set(&mut self, s: Source, v: Option<String>) {
        match s {
            Source::BomObs => self.bom_obs = v,
            Source::BomDaily => self.bom_daily = v,
            Source::BomHourly => self.bom_hourly = v,
            Source::BomWarnings => self.bom_warnings = v,
            Source::Om => self.om = v,
            Source::Air => self.air = v,
        }
    }

    /// 0.20.4's file: `{"bomObs": "…", …, "at": ms}`, a missing answer left out.
    pub fn to_json(&self) -> String {
        let mut o = Map::new();
        for s in Source::ALL {
            if let Some(v) = self.get(s) {
                o.insert(s.key().into(), Value::from(v.clone()));
            }
        }
        o.insert("at".into(), Value::from(self.fetched_at));
        to_android(&Value::Object(o))
    }

    /// From the file; `None` when it's broken.
    pub fn from_json(text: &str) -> Option<Raw> {
        let v: Value = serde_json::from_str(text).ok()?;
        let o = v.as_object()?;
        let mut r = Raw {
            fetched_at: opt_i64(o, "at"),
            ..Raw::default()
        };
        for s in Source::ALL {
            r.set(s, opt_text(o, s.key()));
        }
        Some(r)
    }

    /// Fresh enough not to fetch again unless pulled.
    pub fn is_fresh(&self, now: i64) -> bool {
        self.fetched_at > now - FRESH_MS
    }

    /// Marked to be fetched again next time, still showing what's kept.
    pub fn mark_stale(&mut self) {
        self.fetched_at = 1;
    }
}

/// What came back from one round of requests.
#[derive(Debug, Clone, Default)]
pub struct Round {
    /// Answers that came (already checked with [`accept_answer`]).
    pub got: Vec<(Source, String)>,
    /// Sources that failed.
    pub failed: Vec<Source>,
}

/// Puts a round's answers with what was kept: a failed source keeps its old answer; sources turned off are
/// dropped; the time is now when anything came, else the old time (so "Updated" stays true). The second value says
/// whether to save it: not when nothing came and nothing was kept.
pub fn merge(
    old: Option<&Raw>,
    round: &Round,
    place: &Place,
    s: &Settings,
    now: i64,
) -> (Raw, bool) {
    let bom_on = uses_bom(place, s);
    let on = |src: Source| match src {
        Source::BomObs => bom_on && s.text("src_now") == BOM,
        Source::BomDaily | Source::BomHourly => bom_on && s.text("src_forecast") == BOM,
        Source::BomWarnings => bom_on && s.text("src_warnings") == BOM,
        Source::Om => true,
        Source::Air => s.text("src_air") == OM,
    };
    let mut raw = Raw::default();
    for src in Source::ALL {
        if !on(src) {
            continue;
        }
        let got = round
            .got
            .iter()
            .find(|(g, _)| *g == src)
            .map(|(_, t)| t.clone());
        raw.set(src, got.or_else(|| old.and_then(|o| o.get(src).cloned())));
    }
    raw.fetched_at = if round.got.is_empty() {
        old.map_or(0, |o| o.fetched_at)
    } else {
        now
    };
    raw.problems = round.failed.iter().map(|f| f.words()).collect();
    let save = !round.got.is_empty() || old.is_some();
    (raw, save)
}

/// The time zone a place learns from Open-Meteo's answer, when it has none yet.
pub fn learned_zone(place: &Place, raw: &Raw) -> Option<String> {
    if place.timezone.is_some() {
        return None;
    }
    raw.om
        .as_deref()
        .and_then(openmeteo::parse_forecast)
        .and_then(|f| f.timezone)
}

/// The weather for a place from its kept answers (`settings`' `src_forecast` and `src_now`), at `now`.
pub fn combine(place: &Place, raw: &Raw, s: &Settings, now: i64) -> Weather {
    combine_with(
        place,
        raw,
        s.text("src_forecast") == BOM,
        s.text("src_now") == BOM,
        now,
    )
}

/// [`combine`] with the two choices given.
pub fn combine_with(
    place: &Place,
    raw: &Raw,
    bom_forecast: bool,
    bom_now: bool,
    now: i64,
) -> Weather {
    let om = raw.om.as_deref().and_then(openmeteo::parse_forecast);
    let zone_name = place
        .timezone
        .clone()
        .or_else(|| om.as_ref().and_then(|f| f.timezone.clone()))
        .unwrap_or_else(|| "UTC".into());
    let tz = zone(&zone_name).unwrap_or(jiff::tz::TimeZone::UTC);
    let mut credits: Vec<String> = Vec::new();

    let om_now = om.as_ref().and_then(|f| f.now.clone());
    let bom_obs = if bom_now {
        raw.bom_obs
            .as_deref()
            .and_then(|t| bom::parse_observations(t, om_now.as_ref().is_some_and(|n| n.is_night)))
    } else {
        None
    };
    let now_w = match (&bom_obs, &om_now) {
        (Some(b), Some(m)) => {
            let mut n = b.clone();
            n.temp_c = b.temp_c.or(m.temp_c);
            n.feels_c = b.feels_c.or(m.feels_c);
            n.humidity = b.humidity.or(m.humidity);
            n.wind_kmh = b.wind_kmh.or(m.wind_kmh);
            n.gust_kmh = b.gust_kmh.or(m.gust_kmh);
            n.wind_from = b.wind_from.or(m.wind_from);
            n.wind_point = b.wind_point.clone().or_else(|| m.wind_point.clone());
            n.dew_point_c = m.dew_point_c;
            n.pressure_hpa = m.pressure_hpa;
            n.visibility_km = m.visibility_km;
            n.cloud_percent = m.cloud_percent;
            n.code = m.code;
            n.is_night = m.is_night;
            Some(n)
        }
        (Some(b), None) => Some(b.clone()),
        (None, m) => m.clone(),
    };
    if let Some(b) = &bom_obs {
        let station = b
            .station
            .clone()
            .unwrap_or_else(|| w("w_credit_now_station"));
        credits.push(fill("w_credit_now_bom", &[&station]));
    } else if om_now.is_some() {
        credits.push(w("w_credit_now_om"));
    }

    let bom_days = if bom_forecast {
        raw.bom_daily
            .as_deref()
            .map(|t| bom::parse_daily(t, &tz))
            .unwrap_or_default()
    } else {
        Vec::new()
    };
    let om_days: Vec<Day> = om.as_ref().map(|f| f.days.clone()).unwrap_or_default();
    const HALF_DAY: i64 = 13 * 3_600_000;
    let mut days: Vec<Day> = bom_days
        .iter()
        .map(|b| {
            let m = om_days.iter().find(|d| (d.date - b.date).abs() < HALF_DAY);
            let mut d = b.clone();
            d.min_c = b.min_c.or(m.and_then(|m| m.min_c));
            d.max_c = b.max_c.or(m.and_then(|m| m.max_c));
            d.wind_kmh = m.and_then(|m| m.wind_kmh);
            d.wind_from = m.and_then(|m| m.wind_from);
            d.humidity_min = m.and_then(|m| m.humidity_min);
            d.humidity_max = m.and_then(|m| m.humidity_max);
            d.sunrise = b.sunrise.or(m.and_then(|m| m.sunrise));
            d.sunset = b.sunset.or(m.and_then(|m| m.sunset));
            d.uv_max = b.uv_max.or(m.and_then(|m| m.uv_max));
            if b.code == Condition::Unknown {
                d.code = m.map_or(b.code, |m| m.code);
            }
            d
        })
        .collect();
    let last_bom = days.iter().map(|d| d.date).max().unwrap_or(i64::MIN);
    days.extend(
        om_days
            .iter()
            .filter(|d| d.date > last_bom.saturating_add(HALF_DAY))
            .cloned(),
    );
    if !bom_days.is_empty() {
        credits.push(w("w_credit_forecast_bom"));
    } else if !om_days.is_empty() {
        credits.push(w("w_credit_forecast_om"));
    }

    let bom_hours = if bom_forecast {
        raw.bom_hourly
            .as_deref()
            .map(bom::parse_hourly)
            .unwrap_or_default()
    } else {
        Vec::new()
    };
    let om_hours = om.as_ref().map(|f| f.hours.clone()).unwrap_or_default();
    let start = now - 3_600_000;
    let hours_all = if bom_hours.is_empty() {
        om_hours.clone()
    } else {
        bom_hours
            .iter()
            .map(|b| {
                let m = om_hours.iter().find(|h| (h.at - b.at).abs() < 31 * 60_000);
                let mut h = b.clone();
                h.feels_c = b.feels_c.or(m.and_then(|m| m.feels_c));
                h.humidity = b.humidity.or(m.and_then(|m| m.humidity));
                h.uv = b.uv.or(m.and_then(|m| m.uv));
                h.gust_kmh = b.gust_kmh.or(m.and_then(|m| m.gust_kmh));
                h.wind_from = b.wind_from.or(m.and_then(|m| m.wind_from));
                if b.code == Condition::Unknown {
                    h.code = m.map_or(b.code, |m| m.code);
                }
                h
            })
            .collect()
    };
    let hours: Vec<_> = hours_all
        .into_iter()
        .filter(|h| h.at >= start)
        .take(48)
        .collect();
    if !om_hours.is_empty() {
        credits.push(w("w_credit_hourly_om"));
    }

    let mut warnings: Vec<_> = raw
        .bom_warnings
        .as_deref()
        .map(bom::parse_warnings)
        .unwrap_or_default()
        .into_iter()
        .filter(|x| x.expires.is_none_or(|e| e > now))
        .collect();
    warnings.sort_by_key(|x| {
        (
            if x.level == "major" { 0 } else { 1 },
            -x.issued.unwrap_or(0),
        )
    });
    if raw.bom_warnings.is_some() {
        credits.push(w("w_credit_warnings_bom"));
    }

    let air = raw.air.as_deref().and_then(openmeteo::parse_air);
    if air.is_some() {
        credits.push(w("w_credit_air_om"));
    }

    days.sort_by_key(|d| d.date);
    let today = start_of_day(now, &tz).unwrap_or(i64::MIN);
    days.retain(|d| d.date >= today - 1);

    Weather {
        place_id: place.id.clone(),
        fetched_at: raw.fetched_at,
        now: now_w,
        hours,
        days,
        next_hour: om.map(|f| f.next_hour).unwrap_or_default(),
        warnings,
        air,
        credits,
        problems: raw.problems.clone(),
        zone: if crate::time::zone(&zone_name).is_some() {
            zone_name
        } else {
            "UTC".into()
        },
    }
}

/// The loading card's line: "2 of 5 weather services answered".
pub fn progress_words(answered: usize, total: usize) -> String {
    fill(
        "w_loading_progress",
        &[&answered.to_string(), &total.to_string()],
    )
}

/// The problems line on Today, when some sources failed this time.
pub fn problems_line(w: &Weather) -> Option<String> {
    if w.problems.is_empty() {
        None
    } else {
        Some(fill("w_problems", &[&w.problems.join(", ")]))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::DaySource;
    use serde_json::json;

    fn place() -> Place {
        let mut p = Place::new("p", "Bohle Plains", "QLD", -19.31, 146.73);
        p.geohash = Some("rk864uf".into());
        p.timezone = Some("Australia/Brisbane".into());
        p
    }

    const NOW: i64 = 1_797_206_400_000; // 2026-12-14 00:00 UTC, 10 am in Brisbane
    const HOUR: i64 = 3_600_000;

    /// An Open-Meteo answer around NOW, as 0.20.4's `Samples.openMeteo`.
    pub(crate) fn om_sample() -> String {
        let tz = zone("Australia/Brisbane").unwrap();
        let today = start_of_day(NOW, &tz).unwrap();
        let hours: Vec<i64> = (0..48).map(|i| NOW / 1000 + i * 3600).collect();
        let days: Vec<i64> = (0..14).map(|i| today / 1000 + i * 86_400).collect();
        let q: Vec<i64> = (0..8).map(|i| NOW / 1000 + i * 900).collect();
        json!({
            "timezone": "Australia/Brisbane",
            "current": {"time": NOW / 1000, "temperature_2m": 31.4, "apparent_temperature": 35.0, "relative_humidity_2m": 62,
                "dew_point_2m": 23.1, "is_day": 1, "weather_code": 2, "cloud_cover": 40, "pressure_msl": 1008.2,
                "wind_speed_10m": 20.0, "wind_direction_10m": 112, "wind_gusts_10m": 41.0, "visibility": 24140.0},
            "hourly": {"time": hours, "temperature_2m": hours.iter().enumerate().map(|(i, _)| 30.0 - i as f64 * 0.1).collect::<Vec<_>>(),
                "apparent_temperature": vec![33.0; 48],
                "precipitation_probability": (0..48).map(|i| if (1..=3).contains(&i) { 70 } else { 10 }).collect::<Vec<_>>(),
                "precipitation": vec![0.0; 48], "weather_code": vec![95; 48], "wind_speed_10m": vec![15.0; 48],
                "wind_direction_10m": vec![120; 48], "wind_gusts_10m": vec![30.0; 48], "relative_humidity_2m": vec![70; 48],
                "uv_index": vec![5.0; 48], "is_day": vec![1; 48]},
            "daily": {"time": days, "weather_code": vec![3; 14], "temperature_2m_max": vec![33.0; 14],
                "temperature_2m_min": vec![23.0; 14], "precipitation_sum": vec![2.0; 14],
                "precipitation_probability_max": vec![40; 14], "uv_index_max": vec![11.5; 14],
                "wind_speed_10m_max": vec![25.0; 14], "wind_direction_10m_dominant": vec![110; 14],
                "sunrise": days.iter().map(|d| d + 5 * 3600).collect::<Vec<_>>(),
                "sunset": days.iter().map(|d| d + 18 * 3600).collect::<Vec<_>>(),
                "relative_humidity_2m_min": vec![50; 14], "relative_humidity_2m_max": vec![90; 14]},
            "minutely_15": {"time": q, "precipitation": (0..8).map(|i| if i >= 2 { 0.6 } else { 0.0 }).collect::<Vec<_>>()}
        })
        .to_string()
    }

    /// BOM's 7 days around NOW, as 0.20.4's `Samples.bomDaily`.
    pub(crate) fn bom_daily_sample() -> String {
        let tz = zone("Australia/Brisbane").unwrap();
        let today = start_of_day(NOW, &tz).unwrap();
        let data: Vec<Value> = (0..7)
            .map(|i| {
                let at = jiff::Timestamp::from_millisecond(today + i * 86_400_000).unwrap();
                json!({"date": at.to_string(), "temp_max": 34, "temp_min": if i == 0 { Value::Null } else { json!(22) },
                    "icon_descriptor": "storm", "short_text": "Storms.", "extended_text": "Hot and humid. Storms likely.",
                    "rain": {"chance": 80, "amount": {"min": 1, "max": 10}}})
            })
            .collect();
        json!({ "data": data }).to_string()
    }

    #[test]
    fn bom_for_the_forecast_models_for_the_rest() {
        let obs = r#"{"metadata":{"issue_time":"2026-12-13T23:51:00Z"},"data":{"temp":30.1,"humidity":60,"wind":{"speed_kilometre":24,"direction":"ESE"},"station":{"name":"Townsville"}}}"#;
        let raw = Raw {
            bom_obs: Some(obs.into()),
            bom_daily: Some(bom_daily_sample()),
            om: Some(om_sample()),
            fetched_at: 1,
            ..Raw::default()
        };
        let w = combine_with(&place(), &raw, true, true, NOW);
        let n = w.now.clone().unwrap();
        assert_eq!(n.temp_c, Some(30.1));
        assert_eq!(n.pressure_hpa, Some(1008.2));
        assert!(n.visibility_km.is_some());
        assert_eq!(n.code, Condition::PartlyCloudy);
        assert_eq!(w.days.first().unwrap().source, DaySource::Bom);
        assert_eq!(
            w.days.iter().filter(|d| d.source == DaySource::Bom).count(),
            7
        );
        assert!(w.days.iter().any(|d| d.source == DaySource::Models));
        assert_eq!(w.days.len(), 14);
        // BOM's missing low for today comes from the models
        assert_eq!(w.days[0].min_c, Some(23.0));
        assert_eq!(w.days[0].wind_kmh, Some(25.0));
        assert_eq!(
            w.days[0].text.as_deref(),
            Some("Hot and humid. Storms likely.")
        );
        let dates: Vec<i64> = w.days.iter().map(|d| d.date).collect();
        let mut sorted = dates.clone();
        sorted.sort_unstable();
        sorted.dedup();
        assert_eq!(dates, sorted);
        assert_eq!(w.hours.len(), 48);
        assert_eq!(w.next_hour.len(), 8);
        assert_eq!(
            w.credits,
            vec![
                "Now: BOM Townsville",
                "Forecast: BOM",
                "Hourly detail and next hour: Open-Meteo"
            ]
        );
        assert_eq!(w.zone, "Australia/Brisbane");
    }

    #[test]
    fn models_only_when_bom_is_off() {
        let raw = Raw {
            bom_daily: Some(bom_daily_sample()),
            om: Some(om_sample()),
            fetched_at: 1,
            ..Raw::default()
        };
        let w = combine_with(&place(), &raw, false, false, NOW);
        assert!(w.days.iter().all(|d| d.source == DaySource::Models));
        assert_eq!(w.now.unwrap().temp_c, Some(31.4));
        assert_eq!(w.credits[0], "Now: Open-Meteo");
    }

    #[test]
    fn hours_from_an_hour_ago_and_old_days_dropped() {
        let raw = Raw {
            om: Some(om_sample()),
            ..Raw::default()
        };
        let later = NOW + 5 * HOUR + 1;
        let w = combine_with(&place(), &raw, true, true, later);
        assert_eq!(w.hours.first().unwrap().at, NOW + 5 * HOUR);
        assert_eq!(w.hours.len(), 43);
        let two_days = combine_with(&place(), &raw, true, true, NOW + 48 * HOUR);
        assert_eq!(two_days.days.len(), 12);
    }

    #[test]
    fn nothing_fetched_yet_and_broken_answers() {
        let w = combine_with(&place(), &Raw::default(), true, true, NOW);
        assert!(w.is_empty());
        let broken = Raw {
            bom_obs: Some("<html>".into()),
            bom_daily: Some("{".into()),
            om: Some("[]".into()),
            air: Some("nope".into()),
            bom_warnings: Some("{}".into()),
            ..Raw::default()
        };
        let w = combine_with(&place(), &broken, true, true, NOW);
        assert!(w.now.is_none() && w.air.is_none() && w.days.is_empty());
        assert_eq!(w.credits, vec!["Warnings and radar: BOM"]);
        let mut nowhere = place();
        nowhere.timezone = Some("Not/AZone".into());
        assert_eq!(
            combine_with(&nowhere, &Raw::default(), true, true, NOW).zone,
            "UTC"
        );
    }

    #[test]
    fn warnings_most_serious_first_expired_dropped() {
        let json = r#"{"data":[
            {"id":"a","title":"Flood Watch","warning_group_type":"minor","issue_time":"2026-12-13T20:00:00Z"},
            {"id":"b","title":"Severe Thunderstorm Warning","warning_group_type":"major","issue_time":"2026-12-13T10:00:00Z"},
            {"id":"c","title":"Severe Thunderstorm Warning","warning_group_type":"major","issue_time":"2026-12-13T12:00:00Z"},
            {"id":"d","title":"Old","expiry_time":"2026-12-13T00:00:00Z"}]}"#;
        let raw = Raw {
            bom_warnings: Some(json.into()),
            ..Raw::default()
        };
        let w = combine_with(&place(), &raw, true, true, NOW);
        assert_eq!(
            w.warnings.iter().map(|x| x.id.as_str()).collect::<Vec<_>>(),
            vec!["c", "b", "a"]
        );
    }

    #[test]
    fn requests_and_merging() {
        let s = Settings::new();
        let mut p = place();
        assert!(uses_bom(&p, &s));
        assert_eq!(lookup_url(&p, &s), None);
        let r = requests(&p, &s);
        assert_eq!(
            r.iter().map(|x| x.source).collect::<Vec<_>>(),
            vec![
                Source::Om,
                Source::Air,
                Source::BomObs,
                Source::BomDaily,
                Source::BomHourly,
                Source::BomWarnings
            ]
        );
        assert!(r.iter().all(|x| x.url.starts_with("https://")));
        assert_eq!(
            r[2].url,
            "https://api.weather.bom.gov.au/v1/locations/rk864u/observations"
        );
        p.geohash = None;
        assert_eq!(
            lookup_url(&p, &s).as_deref(),
            Some("https://api.weather.bom.gov.au/v1/locations?search=-19.3100%2C146.7300")
        );
        assert_eq!(
            geohash_from_lookup(
                &p,
                Some(r#"{"data":[{"geohash":"rk864uf","name":"Bohle Plains"}]}"#)
            ),
            "rk864uf"
        );
        assert_eq!(geohash_from_lookup(&p, None), "rk864ut");
        let london = Place::new("l", "London", "", 51.5, -0.12);
        assert!(!uses_bom(&london, &s));
        assert_eq!(requests(&london, &s).len(), 2);
        let mut off = Settings::new();
        off.set("src_air", &json!("off")).unwrap();
        off.set("src_forecast", &json!("om")).unwrap();
        off.set("src_now", &json!("om")).unwrap();
        off.set("src_warnings", &json!("off")).unwrap();
        assert!(!uses_bom(&place(), &off));
        assert_eq!(requests(&place(), &off).len(), 1);

        assert!(accept_answer("{}"));
        assert!(!accept_answer("[]"));
        assert!(!accept_answer("<html>"));

        let old = Raw {
            om: Some("{\"old\":1}".into()),
            bom_daily: Some("{\"d\":1}".into()),
            air: Some("{}".into()),
            fetched_at: 5,
            ..Raw::default()
        };
        let round = Round {
            got: vec![(Source::BomDaily, "{\"d\":2}".into())],
            failed: vec![Source::Om, Source::Air],
        };
        let (raw, save) = merge(Some(&old), &round, &place(), &s, NOW);
        assert!(save);
        assert_eq!(raw.om.as_deref(), Some("{\"old\":1}"));
        assert_eq!(raw.bom_daily.as_deref(), Some("{\"d\":2}"));
        assert_eq!(raw.fetched_at, NOW);
        assert_eq!(raw.problems, vec!["Open-Meteo", "air quality"]);
        // nothing came: the old time stays; nothing came and nothing kept: not saved
        let none = Round {
            got: vec![],
            failed: vec![Source::Om],
        };
        assert_eq!(merge(Some(&old), &none, &place(), &s, NOW).0.fetched_at, 5);
        assert!(!merge(None, &none, &place(), &s, NOW).1);
        // a source turned off is dropped
        assert_eq!(merge(Some(&old), &none, &place(), &off, NOW).0.air, None);
    }

    #[test]
    fn the_kept_file() {
        let r = Raw {
            om: Some("{\"a\":\"b/c\"}".into()),
            fetched_at: 1700,
            ..Raw::default()
        };
        let text = r.to_json();
        assert_eq!(text, r#"{"om":"{\"a\":\"b\/c\"}","at":1700}"#);
        assert_eq!(Raw::from_json(&text).unwrap(), r);
        assert_eq!(Raw::from_json("nope"), None);
        let mut fresh = Raw {
            fetched_at: NOW - 60_000,
            ..Raw::default()
        };
        assert!(fresh.is_fresh(NOW));
        assert!(!fresh.is_fresh(NOW + FRESH_MS));
        fresh.mark_stale();
        assert!(!fresh.is_fresh(NOW));
        let mut p = place();
        p.timezone = None;
        assert_eq!(
            learned_zone(
                &p,
                &Raw {
                    om: Some(om_sample()),
                    ..Raw::default()
                }
            )
            .as_deref(),
            Some("Australia/Brisbane")
        );
        assert_eq!(
            learned_zone(
                &place(),
                &Raw {
                    om: Some(om_sample()),
                    ..Raw::default()
                }
            ),
            None
        );
        assert_eq!(progress_words(2, 5), "2 of 5 weather services answered");
        let w = Weather {
            problems: vec!["BOM forecast".into(), "air quality".into()],
            ..Weather::default()
        };
        assert!(problems_line(&w)
            .unwrap()
            .starts_with("Couldn't reach BOM forecast, air quality just now."));
        assert_eq!(problems_line(&Weather::default()), None);
    }
}
