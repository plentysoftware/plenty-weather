//! The Bureau of Meteorology, the way BOM's own website and app read it (learned from Socket Weather). Australia
//! only. The phone asks BOM directly; nothing is kept or passed on beyond the phone, which is what BOM's copyright
//! notice allows (personal use). Request addresses and answer readers only: the fetching goes through Plenty Core.

use jiff::tz::TimeZone;
use serde_json::{Map, Value};

use crate::geo;
use crate::json::{fixed, opt_bool, opt_f64, opt_string, opt_text};
use crate::model::{Condition, Day, DaySource, Hour, Now, Warning};
use crate::time::{civil, instant, midnight};

/// BOM's API.
pub const API: &str = "https://api.weather.bom.gov.au/v1";

/// A place BOM knows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Found {
    /// Its geohash (7 characters).
    pub geohash: String,
    /// "Bohle Plains"
    pub name: String,
    /// "QLD"
    pub state: String,
    /// "4817"
    pub postcode: Option<String>,
}

/// `URLEncoder.encode(s, "UTF-8")`: letters, digits and `.-*_` kept, a space as "+", the rest as %XX.
pub fn enc(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        match b {
            b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'.' | b'-' | b'*' | b'_' => {
                out.push(char::from(b))
            }
            b' ' => out.push('+'),
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

/// Search BOM's places: `/locations?search=`.
pub fn search_url(text: &str) -> String {
    format!("{API}/locations?search={}", enc(text))
}

/// BOM's place nearest a point: its search takes "lat,lon" (4 decimals).
pub fn nearest_url(lat: f64, lon: f64) -> String {
    search_url(&format!("{},{}", fixed(lat, 4), fixed(lon, 4)))
}

/// BOM wants 6-character geohashes for forecasts and observations.
fn six(geohash: &str) -> String {
    geohash.chars().take(6).collect()
}

/// `/locations/{6}/observations`
pub fn observations_url(geohash: &str) -> String {
    format!("{API}/locations/{}/observations", six(geohash))
}

/// `/locations/{6}/forecasts/daily`
pub fn daily_url(geohash: &str) -> String {
    format!("{API}/locations/{}/forecasts/daily", six(geohash))
}

/// `/locations/{6}/forecasts/hourly`
pub fn hourly_url(geohash: &str) -> String {
    format!("{API}/locations/{}/forecasts/hourly", six(geohash))
}

/// `/locations/{6}/warnings`
pub fn warnings_url(geohash: &str) -> String {
    format!("{API}/locations/{}/warnings", six(geohash))
}

/// `/warnings/{id}`: one warning's full words.
pub fn warning_url(id: &str) -> String {
    format!("{API}/warnings/{}", enc(id))
}

/// The geohash a place without BOM's own uses (7 characters of its point).
pub fn fallback_geohash(lat: f64, lon: f64) -> String {
    geo::geohash(lat, lon, 7)
}

fn root(json: &str) -> Option<Map<String, Value>> {
    match serde_json::from_str::<Value>(json).ok()? {
        Value::Object(o) => Some(o),
        _ => None,
    }
}

fn data_list(json: &str) -> Vec<Map<String, Value>> {
    root(json)
        .and_then(|o| o.get("data").and_then(Value::as_array).cloned())
        .unwrap_or_default()
        .into_iter()
        .filter_map(|v| match v {
            Value::Object(o) => Some(o),
            _ => None,
        })
        .collect()
}

fn obj<'a>(o: &'a Map<String, Value>, key: &str) -> Option<&'a Map<String, Value>> {
    o.get(key).and_then(Value::as_object)
}

/// A search answer: BOM's places, those without a geohash left out.
pub fn parse_search(json: &str) -> Vec<Found> {
    data_list(json)
        .iter()
        .filter_map(|o| {
            let g = opt_string(o, "geohash");
            if g.trim().is_empty() {
                return None;
            }
            let postcode = opt_string(o, "postcode");
            Some(Found {
                geohash: g,
                name: opt_string(o, "name"),
                state: opt_string(o, "state"),
                postcode: if postcode.trim().is_empty() || postcode == "null" {
                    None
                } else {
                    Some(postcode)
                },
            })
        })
        .collect()
}

/// Observations: what the nearest station measured. `is_night` comes from the models (BOM doesn't say).
pub fn parse_observations(json: &str, is_night: bool) -> Option<Now> {
    let r = root(json)?;
    let d = obj(&r, "data")?;
    let wind = obj(d, "wind");
    let gust = obj(d, "gust");
    let point = wind.and_then(|w| opt_text(w, "direction"));
    Some(Now {
        temp_c: opt_f64(d, "temp"),
        feels_c: opt_f64(d, "temp_feels_like"),
        humidity: opt_f64(d, "humidity").map(|h| h as i64),
        wind_kmh: wind.and_then(|w| opt_f64(w, "speed_kilometre")),
        gust_kmh: gust.and_then(|g| opt_f64(g, "speed_kilometre")),
        wind_from: point.as_deref().and_then(geo::degrees),
        wind_point: point,
        rain_since_9am_mm: opt_f64(d, "rain_since_9am"),
        code: Condition::Unknown,
        is_night,
        station: obj(d, "station").and_then(|s| opt_text(s, "name")),
        observed_at: obj(&r, "metadata")
            .and_then(|m| opt_text(m, "issue_time"))
            .and_then(|t| instant(&t)),
        ..Now::default()
    })
}

/// The daily forecast. BOM's "date" is local midnight written in UTC: an hour is added before the day is taken,
/// so a day-light-saving edge can't land it on the day before.
pub fn parse_daily(json: &str, tz: &TimeZone) -> Vec<Day> {
    data_list(json)
        .iter()
        .filter_map(|o| {
            let at = opt_text(o, "date").and_then(|d| instant(&d))?;
            let day = civil(at + 3_600_000, tz)?.date();
            let rain = obj(o, "rain");
            let amount = rain.and_then(|r| obj(r, "amount"));
            let uv = obj(o, "uv");
            let astro = obj(o, "astronomical");
            let t = |m: Option<&Map<String, Value>>, k: &str| {
                m.and_then(|m| opt_text(m, k)).and_then(|s| instant(&s))
            };
            Some(Day {
                date: midnight(day, tz)?,
                min_c: opt_f64(o, "temp_min"),
                max_c: opt_f64(o, "temp_max"),
                rain_chance: rain.and_then(|r| opt_f64(r, "chance")).map(|c| c as i64),
                rain_min_mm: amount.and_then(|a| opt_f64(a, "min")),
                rain_max_mm: amount.and_then(|a| opt_f64(a, "max")),
                uv_max: uv.and_then(|u| opt_f64(u, "max_index")),
                wind_kmh: None,
                wind_from: None,
                humidity_min: None,
                humidity_max: None,
                sunrise: t(astro, "sunrise_time"),
                sunset: t(astro, "sunset_time"),
                code: Condition::from_bom(opt_text(o, "icon_descriptor").as_deref()),
                short: opt_text(o, "short_text"),
                text: opt_text(o, "extended_text"),
                source: DaySource::Bom,
                sun_protect_from: t(uv, "start_time"),
                sun_protect_to: t(uv, "end_time"),
                fire_danger: opt_text(o, "fire_danger"),
            })
        })
        .collect()
}

/// The hourly forecast.
pub fn parse_hourly(json: &str) -> Vec<Hour> {
    data_list(json)
        .iter()
        .filter_map(|o| {
            let at = opt_text(o, "time").and_then(|t| instant(&t))?;
            let rain = obj(o, "rain");
            let wind = obj(o, "wind");
            let point = wind.and_then(|w| opt_text(w, "direction"));
            Some(Hour {
                at,
                temp_c: opt_f64(o, "temp"),
                feels_c: opt_f64(o, "temp_feels_like"),
                rain_chance: rain.and_then(|r| opt_f64(r, "chance")).map(|c| c as i64),
                rain_mm: rain
                    .and_then(|r| obj(r, "amount"))
                    .and_then(|a| opt_f64(a, "max").or_else(|| opt_f64(a, "min"))),
                wind_kmh: wind.and_then(|w| opt_f64(w, "speed_kilometre")),
                gust_kmh: wind.and_then(|w| opt_f64(w, "gust_speed_kilometre")),
                wind_from: point.as_deref().and_then(geo::degrees),
                humidity: opt_f64(o, "relative_humidity").map(|h| h as i64),
                uv: opt_f64(o, "uv"),
                code: Condition::from_bom(opt_text(o, "icon_descriptor").as_deref()),
                is_night: opt_bool(o, "is_night", false),
            })
        })
        .collect()
}

/// A place's warnings, cancelled ones left out.
pub fn parse_warnings(json: &str) -> Vec<Warning> {
    data_list(json)
        .iter()
        .filter_map(|o| {
            let id = opt_text(o, "id")?;
            let title = opt_string(o, "title");
            let short = opt_string(o, "short_title");
            let level = opt_string(o, "warning_group_type");
            Some(Warning {
                id,
                kind: kind_of(&opt_string(o, "type"), &title).to_string(),
                title: if title.trim().is_empty() {
                    short.clone()
                } else {
                    title.clone()
                },
                short: if short.trim().is_empty() {
                    title
                } else {
                    short
                },
                level: if level.trim().is_empty() {
                    "minor".into()
                } else {
                    level
                },
                issued: opt_text(o, "issue_time").and_then(|t| instant(&t)),
                expires: opt_text(o, "expiry_time").and_then(|t| instant(&t)),
                phase: opt_text(o, "phase"),
                message: None,
                area: opt_text(o, "state"),
            })
        })
        .filter(|w| w.phase.as_deref() != Some("cancelled"))
        .collect()
}

/// One warning's full words (BOM sends HTML in `data.message`; `data` may be a list): plain words, paragraphs kept.
pub fn parse_warning_text(json: &str) -> Option<String> {
    let r = root(json)?;
    let o = match r.get("data")? {
        Value::Object(o) => o.clone(),
        Value::Array(a) => a.first()?.as_object()?.clone(),
        _ => return None,
    };
    opt_text(&o, "message").map(|h| plain(&h))
}

fn tag_name(t: &str) -> String {
    t.trim_start_matches('/')
        .chars()
        .take_while(|c| c.is_ascii_alphanumeric())
        .collect::<String>()
        .to_lowercase()
}

/// HTML to plain words: line breaks and block ends as new lines, list items as "• ", tags dropped, the common
/// entities read, each line trimmed, at most one empty line in a row.
pub fn plain(html: &str) -> String {
    let mut out = String::new();
    let mut rest = html;
    while let Some(p) = rest.find('<') {
        out.push_str(rest.get(..p).unwrap_or_default());
        let after = rest.get(p + 1..).unwrap_or_default();
        match after.find('>') {
            Some(e) => {
                let tag = after.get(..e).unwrap_or_default();
                let name = tag_name(tag);
                let closing = tag.starts_with('/');
                let block = ["p", "div", "h1", "h2", "h3", "h4", "h5", "h6", "li", "tr"]
                    .contains(&name.as_str());
                if (name == "br" && !closing) || (closing && block) {
                    out.push('\n');
                } else if !closing && name == "li" {
                    out.push_str("• ");
                }
                rest = after.get(e + 1..).unwrap_or_default();
            }
            None => {
                out.push('<');
                rest = after;
            }
        }
    }
    out.push_str(rest);
    let text = out
        .replace("&nbsp;", " ")
        .replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'");
    let lines: Vec<&str> = text.lines().map(str::trim).collect();
    let mut joined = lines.join("\n");
    while joined.contains("\n\n\n") {
        joined = joined.replace("\n\n\n", "\n\n");
    }
    joined.trim().to_string()
}

/// What kind of warning, from BOM's type and title.
pub fn kind_of(kind: &str, title: &str) -> &'static str {
    let t = format!("{kind} {title}").to_lowercase();
    let has = |w: &str| t.contains(w);
    if has("cyclone") {
        "cyclone"
    } else if has("thunderstorm") || has("storm") {
        "storm"
    } else if has("flood") {
        "flood"
    } else if has("fire") {
        "fire"
    } else if has("heat") {
        "heat"
    } else if has("marine") || has("surf") || has("coastal") {
        "marine"
    } else if has("wind") {
        "wind"
    } else if has("frost") || has("sheep") {
        "cold"
    } else if has("tsunami") {
        "tsunami"
    } else {
        "other"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bne() -> TimeZone {
        TimeZone::get("Australia/Brisbane").unwrap()
    }

    #[test]
    fn addresses() {
        assert_eq!(
            search_url("Bohle Plains"),
            "https://api.weather.bom.gov.au/v1/locations?search=Bohle+Plains"
        );
        assert_eq!(
            nearest_url(-19.31, 146.73),
            "https://api.weather.bom.gov.au/v1/locations?search=-19.3100%2C146.7300"
        );
        assert_eq!(
            daily_url("rk864uf"),
            "https://api.weather.bom.gov.au/v1/locations/rk864u/forecasts/daily"
        );
        assert_eq!(
            observations_url("rk8"),
            "https://api.weather.bom.gov.au/v1/locations/rk8/observations"
        );
        assert_eq!(
            hourly_url("rk864u"),
            "https://api.weather.bom.gov.au/v1/locations/rk864u/forecasts/hourly"
        );
        assert_eq!(
            warnings_url("rk864u"),
            "https://api.weather.bom.gov.au/v1/locations/rk864u/warnings"
        );
        assert_eq!(
            warning_url("QLD_PW014 IDQ21035"),
            "https://api.weather.bom.gov.au/v1/warnings/QLD_PW014+IDQ21035"
        );
        assert_eq!(fallback_geohash(-19.31, 146.73).len(), 7);
        assert_eq!(enc("a/b&é"), "a%2Fb%26%C3%A9");
    }

    #[test]
    fn observations() {
        let json = r#"{"metadata":{"response_timestamp":"2020-12-24T07:56:38Z","issue_time":"2020-12-24T07:51:01Z"},
            "data":{"temp":25.2,"temp_feels_like":20,"wind":{"speed_kilometre":22,"speed_knot":12,"direction":"WNW"},
            "gust":{"speed_kilometre":26,"speed_knot":14},"rain_since_9am":0,"humidity":28,
            "station":{"bom_id":"070351","name":"Canberra","distance":7204}}}"#;
        let n = parse_observations(json, false).unwrap();
        assert_eq!(n.temp_c, Some(25.2));
        assert_eq!(n.wind_kmh, Some(22.0));
        assert_eq!(n.gust_kmh, Some(26.0));
        assert_eq!(n.wind_point.as_deref(), Some("WNW"));
        assert_eq!(n.wind_from, Some(292.5));
        assert_eq!(n.humidity, Some(28));
        assert_eq!(n.station.as_deref(), Some("Canberra"));
        assert_eq!(n.observed_at, instant("2020-12-24T07:51:01Z"));
        let gaps = parse_observations(r#"{"data":{"temp":30,"wind":null,"humidity":null}}"#, true)
            .unwrap();
        assert_eq!(gaps.temp_c, Some(30.0));
        assert_eq!(gaps.wind_kmh, None);
        assert!(gaps.is_night);
        assert_eq!(parse_observations(r#"{"metadata":{}}"#, false), None);
        assert_eq!(parse_observations("<html>", false), None);
    }

    #[test]
    fn daily() {
        let json = r#"{"data":[{"rain":{"amount":{"min":0,"max":null,"units":"mm"},"chance":5},
            "uv":{"category":"veryhigh","end_time":"2020-11-07T05:30:00Z","max_index":9,"start_time":"2020-11-06T22:00:00Z"},
            "astronomical":{"sunrise_time":"2020-11-06T18:56:27Z","sunset_time":"2020-11-07T08:40:29Z"},
            "date":"2020-11-06T14:00:00Z","temp_max":21,"temp_min":null,
            "extended_text":"Partly cloudy. Light winds.","icon_descriptor":"mostly_sunny","short_text":"Partly cloudy.","fire_danger":"High"},
            {"rain":{"amount":{"min":1,"max":5,"units":"mm"},"chance":60},"uv":{"max_index":12},"date":"2020-11-07T14:00:00Z",
            "temp_max":30,"temp_min":22,"icon_descriptor":"storm","short_text":"Storms."},
            {"date":"not a date"}]}"#;
        let d = parse_daily(json, &bne());
        assert_eq!(d.len(), 2);
        assert_eq!(d[0].max_c, Some(21.0));
        assert_eq!(d[0].min_c, None);
        assert_eq!(d[0].code, Condition::MostlyClear);
        assert_eq!(d[0].fire_danger.as_deref(), Some("High"));
        assert_eq!(d[0].uv_max, Some(9.0));
        assert_eq!(d[0].source, DaySource::Bom);
        assert_eq!(d[0].sun_protect_from, instant("2020-11-06T22:00:00Z"));
        // the 14:00 UTC date is Brisbane's midnight of the 7th
        assert_eq!(Some(d[0].date), instant("2020-11-06T14:00:00Z"));
        assert_eq!(d[1].code, Condition::Storm);
        assert_eq!((d[1].rain_min_mm, d[1].rain_max_mm), (Some(1.0), Some(5.0)));
        assert!(parse_daily("[]", &bne()).is_empty());
    }

    #[test]
    fn hourly() {
        let json = r#"{"data":[{"time":"2026-12-14T05:00:00Z","temp":31,"temp_feels_like":35,"rain":{"chance":40,"amount":{"min":0,"max":0.4}},
            "wind":{"speed_kilometre":26,"direction":"NE","gust_speed_kilometre":39},"relative_humidity":62,"uv":9,"icon_descriptor":"shower","is_night":false},
            {"time":"2026-12-14T06:00:00Z","rain":{"amount":{"min":0.2}},"is_night":true},{"temp":1}]}"#;
        let h = parse_hourly(json);
        assert_eq!(h.len(), 2);
        assert_eq!(h[0].rain_mm, Some(0.4));
        assert_eq!(h[0].wind_from, Some(45.0));
        assert_eq!(h[0].gust_kmh, Some(39.0));
        assert_eq!(h[0].code, Condition::Showers);
        assert_eq!(h[1].rain_mm, Some(0.2));
        assert!(h[1].is_night);
    }

    #[test]
    fn warnings() {
        let json = r#"{"data":[
            {"id":"QLD_PW014_IDQ21035","type":"severe_thunderstorm_warning","title":"Severe Thunderstorm Warning for Townsville",
             "short_title":"Severe Thunderstorm Warning","state":"QLD","warning_group_type":"major","issue_time":"2026-12-05T03:52:00Z",
             "expiry_time":"2099-12-05T10:00:00Z","phase":"new"},
            {"id":"QLD_TC","type":"tropical_cyclone_watch","title":"Tropical Cyclone Watch","short_title":"Cyclone Watch",
             "state":"QLD","warning_group_type":"major","phase":"update"},
            {"id":"X","type":"flood_watch","title":"","short_title":"Flood Watch"},
            {"id":"OLD","type":"flood_watch","title":"Flood Watch","short_title":"Flood Watch","phase":"cancelled"}]}"#;
        let w = parse_warnings(json);
        assert_eq!(w.len(), 3);
        assert_eq!(w[0].kind, "storm");
        assert_eq!(w[0].level, "major");
        assert_eq!(w[1].kind, "cyclone");
        assert_eq!(w[2].title, "Flood Watch");
        assert_eq!(w[2].level, "minor");
        assert_eq!(kind_of("", "Sheep Graziers Warning"), "cold");
        assert_eq!(kind_of("", "Surf warning"), "marine");
        assert_eq!(kind_of("", "Anything"), "other");
    }

    #[test]
    fn warning_text_is_plain_words() {
        let json = r#"{"data":{"message":"<p>For people in <b>Townsville</b>.</p><ul><li>Damaging winds</li><li>Hail</li></ul>&amp; more<br/>Next"}}"#;
        let t = parse_warning_text(json).unwrap();
        assert_eq!(
            t,
            "For people in Townsville.\n• Damaging winds\n• Hail\n& more\nNext"
        );
        let list = r#"{"data":[{"message":"<p>a</p>\n\n\n\n<p>b</p>"}]}"#;
        assert_eq!(parse_warning_text(list).unwrap(), "a\n\nb");
        assert_eq!(parse_warning_text(r#"{"data":{}}"#), None);
        assert_eq!(plain("1 < 2"), "1 < 2");
    }

    #[test]
    fn search() {
        let f = parse_search(
            r#"{"data":[{"geohash":"rk864uf","id":"Bohle Plains-rk864uf","name":"Bohle Plains","postcode":"4817","state":"QLD"},{"geohash":"","name":"x"},{"geohash":"r1","postcode":null}]}"#,
        );
        assert_eq!(f.len(), 2);
        assert_eq!(f[0].geohash, "rk864uf");
        assert_eq!(f[0].postcode.as_deref(), Some("4817"));
        assert_eq!(f[1].postcode, None);
        assert!(parse_search("nonsense").is_empty());
    }
}
