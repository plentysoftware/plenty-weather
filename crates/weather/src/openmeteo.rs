//! Open-Meteo (open-meteo.com): free, open-source weather models for anywhere, including BOM's own ACCESS-G. It
//! fills in what BOM's feed doesn't have (hourly detail, 14 days, air quality, the next hour in 15-minute steps)
//! and is the whole forecast outside Australia. Three ways to reach it (`om_mode`): the free public service, the
//! person's own API key, or their own server (https only). Request addresses and answer readers only.

use serde_json::{Map, Value};

use crate::bom::enc;
use crate::geo;
use crate::json::{fixed, opt_f64, opt_string, opt_text, value_f64, value_i64};
use crate::model::{Air, Condition, Day, DaySource, Hour, Now, Quarter};
use crate::place::Place;

/// The free service.
pub const PUBLIC: &str = "https://api.open-meteo.com";
/// The paid service (with a key).
pub const PAID: &str = "https://customer-api.open-meteo.com";
/// Free air quality.
pub const PUBLIC_AIR: &str = "https://air-quality-api.open-meteo.com";
/// Paid air quality.
pub const PAID_AIR: &str = "https://customer-air-quality-api.open-meteo.com";
/// Place search.
pub const GEOCODING: &str = "https://geocoding-api.open-meteo.com";

/// The models people can choose (`om_model`), in the page's order; `best_match` lets Open-Meteo pick.
pub const MODELS: [&str; 10] = [
    "best_match",
    "bom_access_global",
    "ecmwf_ifs025",
    "ecmwf_aifs025_single",
    "gfs_seamless",
    "icon_seamless",
    "gem_seamless",
    "jma_seamless",
    "ukmo_seamless",
    "meteofrance_seamless",
];

/// A model's name on the page ("Best match", "BOM ACCESS-G"…), or the id itself for one not on the list.
pub fn model_name(id: &str) -> String {
    if MODELS.contains(&id) {
        crate::words::w(&format!("w_model_{id}"))
    } else {
        id.to_string()
    }
}

/// Where requests go and how they're signed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Endpoint {
    /// Forecasts.
    pub base: String,
    /// Air quality.
    pub air_base: String,
    /// The API key, if any.
    pub key: Option<String>,
}

impl Endpoint {
    /// The free service.
    pub fn public() -> Endpoint {
        Endpoint {
            base: PUBLIC.into(),
            air_base: PUBLIC_AIR.into(),
            key: None,
        }
    }

    /// From the settings: `om_mode` "key" (the paid service with `om_key`), "own" (`om_server`, only if it starts
    /// with https://, else the free service) or the free service.
    pub fn from_settings(mode: &str, key: &str, server: &str) -> Endpoint {
        match mode {
            "key" => Endpoint {
                base: PAID.into(),
                air_base: PAID_AIR.into(),
                key: Some(key.trim().to_string()),
            },
            "own" if server.trim().starts_with("https://") => Endpoint {
                base: server.trim().into(),
                air_base: server.trim().into(),
                key: None,
            },
            _ => Endpoint::public(),
        }
    }

    fn with_key(&self, url: String) -> String {
        match self.key.as_deref() {
            Some(k) if !k.trim().is_empty() => format!("{url}&apikey={}", enc(k)),
            _ => url,
        }
    }
}

const CURRENT: &str =
    "temperature_2m,apparent_temperature,relative_humidity_2m,dew_point_2m,is_day,precipitation,\
weather_code,cloud_cover,pressure_msl,wind_speed_10m,wind_direction_10m,wind_gusts_10m,visibility";
const HOURLY: &str =
    "temperature_2m,apparent_temperature,precipitation_probability,precipitation,weather_code,\
wind_speed_10m,wind_direction_10m,wind_gusts_10m,relative_humidity_2m,uv_index,is_day";
const DAILY: &str = "weather_code,temperature_2m_max,temperature_2m_min,precipitation_sum,precipitation_probability_max,\
uv_index_max,wind_speed_10m_max,wind_direction_10m_dominant,sunrise,sunset,relative_humidity_2m_min,relative_humidity_2m_max";

/// A coordinate to 4 decimals (about 10 m: plenty, and no more precise than it needs to be).
pub fn coord(v: f64) -> String {
    fixed(v, 4)
}

/// The forecast: now, 48 hours, 14 days and the next 2 hours in 15-minute steps.
pub fn forecast_url(e: &Endpoint, lat: f64, lon: f64, model: &str) -> String {
    let models = if !model.trim().is_empty() && model != "best_match" {
        format!("&models={}", enc(model))
    } else {
        String::new()
    };
    e.with_key(format!(
        "{}/v1/forecast?latitude={}&longitude={}&current={CURRENT}&hourly={HOURLY}&daily={DAILY}&minutely_15=precipitation\
&forecast_days=14&forecast_hours=48&forecast_minutely_15=8&past_minutely_15=0&timezone=auto&timeformat=unixtime{models}",
        e.base.trim_end_matches('/'),
        coord(lat),
        coord(lon)
    ))
}

/// Air quality and pollen now.
pub fn air_url(e: &Endpoint, lat: f64, lon: f64) -> String {
    e.with_key(format!(
        "{}/v1/air-quality?latitude={}&longitude={}\
&current=us_aqi,pm2_5,pm10,ozone,grass_pollen,birch_pollen,alder_pollen,olive_pollen,mugwort_pollen,ragweed_pollen\
&timezone=auto&timeformat=unixtime",
        e.air_base.trim_end_matches('/'),
        coord(lat),
        coord(lon)
    ))
}

/// Places for a name, worldwide.
pub fn search_url(text: &str) -> String {
    format!(
        "{GEOCODING}/v1/search?name={}&count=12&language=en&format=json",
        enc(text)
    )
}

/// The connection check's "Internet" request.
pub const INTERNET_CHECK_URL: &str =
    "https://api.open-meteo.com/v1/forecast?latitude=0&longitude=0&current=temperature_2m";

fn root(json: &str) -> Option<Map<String, Value>> {
    match serde_json::from_str::<Value>(json).ok()? {
        Value::Object(o) => Some(o),
        _ => None,
    }
}

/// A search answer as places (not yet added: id `om-<id>`, or `om-` and an 8-character geohash).
pub fn parse_search(json: &str) -> Vec<Place> {
    let Some(r) = root(json) else {
        return Vec::new();
    };
    let Some(list) = r.get("results").and_then(Value::as_array) else {
        return Vec::new();
    };
    list.iter()
        .filter_map(Value::as_object)
        .filter_map(|o| {
            let lat = opt_f64(o, "latitude")?;
            let lon = opt_f64(o, "longitude")?;
            let mut area: Vec<String> = Vec::new();
            for k in ["admin1", "country"] {
                if let Some(a) = opt_text(o, k) {
                    if !area.contains(&a) {
                        area.push(a);
                    }
                }
            }
            Some(Place {
                id: format!(
                    "om-{}",
                    opt_text(o, "id").unwrap_or_else(|| geo::geohash(lat, lon, 8))
                ),
                name: opt_string(o, "name"),
                area: area.join(", "),
                lat,
                lon,
                mine: false,
                geohash: None,
                timezone: opt_text(o, "timezone"),
            })
        })
        .collect()
}

/// What a forecast answer holds.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Forecast {
    /// Right now.
    pub now: Option<Now>,
    /// Every hour sent.
    pub hours: Vec<Hour>,
    /// Every day sent.
    pub days: Vec<Day>,
    /// 15-minute steps with a rain value.
    pub next_hour: Vec<Quarter>,
    /// The place's time zone ("Australia/Brisbane").
    pub timezone: Option<String>,
}

fn at(o: &Map<String, Value>, key: &str, i: usize) -> Option<f64> {
    o.get(key)?.as_array()?.get(i).and_then(value_f64)
}

fn times(o: &Map<String, Value>) -> Vec<i64> {
    o.get("time")
        .and_then(Value::as_array)
        .map(|a| a.iter().map(|v| value_i64(v).unwrap_or(0)).collect())
        .unwrap_or_default()
}

/// A forecast answer. A broken answer is `None`.
pub fn parse_forecast(json: &str) -> Option<Forecast> {
    let r = root(json)?;
    let now = r.get("current").and_then(Value::as_object).map(|c| {
        let day = opt_f64(c, "is_day").is_none_or(|d| d >= 1.0);
        let dir = opt_f64(c, "wind_direction_10m");
        Now {
            temp_c: opt_f64(c, "temperature_2m"),
            feels_c: opt_f64(c, "apparent_temperature"),
            humidity: opt_f64(c, "relative_humidity_2m").map(|h| h as i64),
            dew_point_c: opt_f64(c, "dew_point_2m"),
            wind_kmh: opt_f64(c, "wind_speed_10m"),
            gust_kmh: opt_f64(c, "wind_gusts_10m"),
            wind_from: dir,
            wind_point: dir.map(|d| geo::compass(d).to_string()),
            pressure_hpa: opt_f64(c, "pressure_msl"),
            // Open-Meteo gives metres
            visibility_km: opt_f64(c, "visibility").map(|m| m / 1000.0),
            rain_since_9am_mm: None,
            cloud_percent: opt_f64(c, "cloud_cover").map(|v| v as i64),
            code: Condition::from_wmo(opt_f64(c, "weather_code").map(|v| v as i64)),
            is_night: !day,
            station: None,
            observed_at: opt_f64(c, "time").map(|s| (s * 1000.0) as i64),
        }
    });
    let hours = r
        .get("hourly")
        .and_then(Value::as_object)
        .map(|h| {
            times(h)
                .into_iter()
                .enumerate()
                .map(|(i, t)| Hour {
                    at: t.saturating_mul(1000),
                    temp_c: at(h, "temperature_2m", i),
                    feels_c: at(h, "apparent_temperature", i),
                    rain_chance: at(h, "precipitation_probability", i).map(|v| v as i64),
                    rain_mm: at(h, "precipitation", i),
                    wind_kmh: at(h, "wind_speed_10m", i),
                    gust_kmh: at(h, "wind_gusts_10m", i),
                    wind_from: at(h, "wind_direction_10m", i),
                    humidity: at(h, "relative_humidity_2m", i).map(|v| v as i64),
                    uv: at(h, "uv_index", i),
                    code: Condition::from_wmo(at(h, "weather_code", i).map(|v| v as i64)),
                    is_night: at(h, "is_day", i).is_some_and(|d| d < 1.0),
                })
                .collect()
        })
        .unwrap_or_default();
    let days = r
        .get("daily")
        .and_then(Value::as_object)
        .map(|d| {
            times(d)
                .into_iter()
                .enumerate()
                .map(|(i, t)| Day {
                    date: t.saturating_mul(1000),
                    min_c: at(d, "temperature_2m_min", i),
                    max_c: at(d, "temperature_2m_max", i),
                    rain_chance: at(d, "precipitation_probability_max", i).map(|v| v as i64),
                    rain_min_mm: None,
                    rain_max_mm: at(d, "precipitation_sum", i),
                    uv_max: at(d, "uv_index_max", i),
                    wind_kmh: at(d, "wind_speed_10m_max", i),
                    wind_from: at(d, "wind_direction_10m_dominant", i),
                    humidity_min: at(d, "relative_humidity_2m_min", i).map(|v| v as i64),
                    humidity_max: at(d, "relative_humidity_2m_max", i).map(|v| v as i64),
                    sunrise: at(d, "sunrise", i).map(|s| (s * 1000.0) as i64),
                    sunset: at(d, "sunset", i).map(|s| (s * 1000.0) as i64),
                    code: Condition::from_wmo(at(d, "weather_code", i).map(|v| v as i64)),
                    short: None,
                    text: None,
                    source: DaySource::Models,
                    sun_protect_from: None,
                    sun_protect_to: None,
                    fire_danger: None,
                })
                .collect()
        })
        .unwrap_or_default();
    let next_hour = r
        .get("minutely_15")
        .and_then(Value::as_object)
        .map(|m| {
            times(m)
                .into_iter()
                .enumerate()
                .filter_map(|(i, t)| {
                    at(m, "precipitation", i).map(|mm| Quarter {
                        at: t.saturating_mul(1000),
                        rain_mm: mm,
                    })
                })
                .collect()
        })
        .unwrap_or_default();
    Some(Forecast {
        now,
        hours,
        days,
        next_hour,
        timezone: opt_text(&r, "timezone"),
    })
}

/// An air quality answer: the US AQI, PM2.5, PM10, ozone, and pollen (tree = birch + alder + olive, weed =
/// mugwort + ragweed; none when every part is missing).
pub fn parse_air(json: &str) -> Option<Air> {
    let r = root(json)?;
    let c = r.get("current")?.as_object()?;
    let sum = |keys: &[&str]| {
        let v: Vec<f64> = keys.iter().filter_map(|k| opt_f64(c, k)).collect();
        if v.is_empty() {
            None
        } else {
            Some(v.iter().sum())
        }
    };
    Some(Air {
        index: opt_f64(c, "us_aqi").map(|v| v as i64),
        pm25: opt_f64(c, "pm2_5"),
        pm10: opt_f64(c, "pm10"),
        ozone: opt_f64(c, "ozone"),
        pollen_grass: opt_f64(c, "grass_pollen"),
        pollen_tree: sum(&["birch_pollen", "alder_pollen", "olive_pollen"]),
        pollen_weed: sum(&["mugwort_pollen", "ragweed_pollen"]),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn urls() {
        let pub_ = Endpoint::public();
        let u = forecast_url(&pub_, -19.3123456, 146.7, "bom_access_global");
        assert!(u.starts_with(
            "https://api.open-meteo.com/v1/forecast?latitude=-19.3123&longitude=146.7000"
        ));
        assert!(u.ends_with("&models=bom_access_global"));
        assert!(u.contains("&forecast_days=14&forecast_hours=48&forecast_minutely_15=8&past_minutely_15=0&timezone=auto&timeformat=unixtime"));
        assert!(!u.contains("apikey"));
        assert!(!forecast_url(&pub_, 0.1, 0.1, "best_match").contains("models="));
        let paid = Endpoint::from_settings("key", "a b", "");
        assert!(forecast_url(&paid, 1.0, 1.0, "").ends_with("&apikey=a+b"));
        assert!(forecast_url(&paid, 1.0, 1.0, "").starts_with(PAID));
        assert!(air_url(&paid, 1.0, 1.0).starts_with(
            "https://customer-air-quality-api.open-meteo.com/v1/air-quality?latitude=1.0000&longitude=1.0000&current=us_aqi,"
        ));
        let own = Endpoint::from_settings("own", "", "https://om.example/");
        assert!(forecast_url(&own, 1.0, 1.0, "").starts_with("https://om.example/v1/forecast?"));
        assert_eq!(
            Endpoint::from_settings("own", "", "http://om.example"),
            Endpoint::public()
        );
        assert_eq!(
            Endpoint::from_settings("weird", "k", "s"),
            Endpoint::public()
        );
        assert_eq!(
            search_url("Bohle Plains"),
            "https://geocoding-api.open-meteo.com/v1/search?name=Bohle+Plains&count=12&language=en&format=json"
        );
        assert_eq!(model_name("ecmwf_aifs025_single"), "ECMWF AIFS (AI)");
        assert_eq!(model_name("meteofrance_seamless"), "Météo-France");
        assert_eq!(model_name("x"), "x");
    }

    #[test]
    fn missing_parts_are_none() {
        let f = parse_forecast(
            r#"{"current":{"temperature_2m":null},"hourly":{"time":[1],"temperature_2m":[null]}}"#,
        )
        .unwrap();
        assert_eq!(f.now.unwrap().temp_c, None);
        assert_eq!(f.hours[0].temp_c, None);
        assert_eq!(f.hours[0].at, 1000);
        assert!(f.days.is_empty());
        assert_eq!(parse_forecast("[]"), None);
        assert_eq!(parse_forecast("{"), None);
    }

    #[test]
    fn search_and_air() {
        let p = parse_search(
            r#"{"results":[{"id":2146142,"name":"Townsville","latitude":-19.26,"longitude":146.81,"admin1":"Queensland","country":"Australia","timezone":"Australia/Brisbane"},{"name":"No point"},{"name":"Singapore","latitude":1.29,"longitude":103.85,"admin1":"Singapore","country":"Singapore"}]}"#,
        );
        assert_eq!(p.len(), 2);
        assert_eq!(p[0].name, "Townsville");
        assert_eq!(p[0].area, "Queensland, Australia");
        assert_eq!(p[0].id, "om-2146142");
        assert_eq!(p[0].timezone.as_deref(), Some("Australia/Brisbane"));
        assert_eq!(p[1].area, "Singapore");
        assert!(p[1].id.starts_with("om-") && p[1].id.len() == 11);
        assert!(parse_search(r#"{"generationtime_ms":0.2}"#).is_empty());
        let a = parse_air(r#"{"current":{"us_aqi":22,"pm2_5":6.1,"grass_pollen":null,"birch_pollen":2.0,"alder_pollen":1.0}}"#).unwrap();
        assert_eq!(a.index, Some(22));
        assert_eq!(a.pollen_grass, None);
        assert_eq!(a.pollen_tree, Some(3.0));
        assert_eq!(a.pollen_weed, None);
        assert_eq!(parse_air("nope"), None);
    }
}
