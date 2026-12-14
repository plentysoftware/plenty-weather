//! The forecast model (0.20.4's `Model.kt`): the weather for one place, put together from every source it was
//! asked of. Everything is kept in the units the sources send (°C, km/h, mm, hPa, km) and converted only when shown
//! ([`crate::units`]). Anything a source didn't send is `None`, so a screen leaves that line out rather than show a
//! wrong value. Times are ms since 1970 (UTC).

use crate::words::w;

/// Weather conditions, as both sources' codes boil down to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Condition {
    /// Sunny or clear.
    Clear,
    /// Mostly sunny or clear.
    MostlyClear,
    /// Partly cloudy.
    PartlyCloudy,
    /// Cloudy.
    Cloudy,
    /// Fog.
    Fog,
    /// Haze.
    Haze,
    /// Dust.
    Dust,
    /// Windy.
    Wind,
    /// Light showers.
    LightShowers,
    /// Showers.
    Showers,
    /// Rain.
    Rain,
    /// Heavy rain.
    HeavyRain,
    /// Storms.
    Storm,
    /// Storms with hail.
    Hail,
    /// Snow.
    Snow,
    /// Frost.
    Frost,
    /// A cyclone.
    Cyclone,
    /// Nothing known.
    #[default]
    Unknown,
}

impl Condition {
    /// BOM's `icon_descriptor` words.
    pub fn from_bom(d: Option<&str>) -> Condition {
        let Some(d) = d else {
            return Condition::Unknown;
        };
        match d.trim().to_lowercase().as_str() {
            "sunny" | "clear" => Condition::Clear,
            "mostly_sunny" => Condition::MostlyClear,
            "partly_cloudy" => Condition::PartlyCloudy,
            "cloudy" => Condition::Cloudy,
            "hazy" | "haze" => Condition::Haze,
            "fog" => Condition::Fog,
            "dust" => Condition::Dust,
            "windy" => Condition::Wind,
            "light_shower" | "light_showers" => Condition::LightShowers,
            "shower" | "showers" => Condition::Showers,
            "light_rain" | "rain" => Condition::Rain,
            "heavy_shower" | "heavy_showers" | "heavy_rain" => Condition::HeavyRain,
            "storm" | "storms" => Condition::Storm,
            "hail" => Condition::Hail,
            "snow" => Condition::Snow,
            "frost" => Condition::Frost,
            "cyclone" | "tropical_cyclone" => Condition::Cyclone,
            _ => Condition::Unknown,
        }
    }

    /// WMO weather codes, as Open-Meteo sends them.
    pub fn from_wmo(code: Option<i64>) -> Condition {
        match code {
            Some(0) => Condition::Clear,
            Some(1) => Condition::MostlyClear,
            Some(2) => Condition::PartlyCloudy,
            Some(3) => Condition::Cloudy,
            Some(45 | 48) => Condition::Fog,
            Some(51 | 53 | 56 | 80) => Condition::LightShowers,
            Some(55 | 57 | 81) => Condition::Showers,
            Some(61 | 63 | 66) => Condition::Rain,
            Some(65 | 67 | 82) => Condition::HeavyRain,
            Some(71 | 73 | 75 | 77 | 85 | 86) => Condition::Snow,
            Some(95) => Condition::Storm,
            Some(96 | 99) => Condition::Hail,
            _ => Condition::Unknown,
        }
    }

    /// Its words ("Sunny" by day, "Clear" at night).
    pub fn words(self, night: bool) -> String {
        w(match self {
            Condition::Clear if night => "w_cond_clear",
            Condition::Clear => "w_cond_sunny",
            Condition::MostlyClear if night => "w_cond_mostly_clear",
            Condition::MostlyClear => "w_cond_mostly_sunny",
            Condition::PartlyCloudy => "w_cond_partly_cloudy",
            Condition::Cloudy => "w_cond_cloudy",
            Condition::Fog => "w_cond_fog",
            Condition::Haze => "w_cond_haze",
            Condition::Dust => "w_cond_dust",
            Condition::Wind => "w_cond_wind",
            Condition::LightShowers => "w_cond_light_showers",
            Condition::Showers => "w_cond_showers",
            Condition::Rain => "w_cond_rain",
            Condition::HeavyRain => "w_cond_heavy_rain",
            Condition::Storm => "w_cond_storm",
            Condition::Hail => "w_cond_hail",
            Condition::Snow => "w_cond_snow",
            Condition::Frost => "w_cond_frost",
            Condition::Cyclone => "w_cond_cyclone",
            Condition::Unknown => "w_cond_unknown",
        })
    }
}

/// Right now.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Now {
    /// Temperature, °C.
    pub temp_c: Option<f64>,
    /// Feels like, °C.
    pub feels_c: Option<f64>,
    /// Humidity, %.
    pub humidity: Option<i64>,
    /// Dew point, °C.
    pub dew_point_c: Option<f64>,
    /// Wind, km/h.
    pub wind_kmh: Option<f64>,
    /// Gusts, km/h.
    pub gust_kmh: Option<f64>,
    /// Degrees the wind comes from, 0 = north.
    pub wind_from: Option<f64>,
    /// "ESE" and so on, when the source gives a compass point instead of degrees.
    pub wind_point: Option<String>,
    /// Pressure, hPa.
    pub pressure_hpa: Option<f64>,
    /// Visibility, km.
    pub visibility_km: Option<f64>,
    /// Rain since 9 am, mm.
    pub rain_since_9am_mm: Option<f64>,
    /// Cloud cover, %.
    pub cloud_percent: Option<i64>,
    /// The condition.
    pub code: Condition,
    /// Night.
    pub is_night: bool,
    /// "Townsville Airport": for the sources line, never the top bar.
    pub station: Option<String>,
    /// When the source measured it (ms), for "Updated 2 min ago".
    pub observed_at: Option<i64>,
}

/// One hour.
#[derive(Debug, Clone, PartialEq)]
pub struct Hour {
    /// Its start (ms).
    pub at: i64,
    /// Temperature, °C.
    pub temp_c: Option<f64>,
    /// Feels like, °C.
    pub feels_c: Option<f64>,
    /// Chance of rain, %.
    pub rain_chance: Option<i64>,
    /// Rain, mm.
    pub rain_mm: Option<f64>,
    /// Wind, km/h.
    pub wind_kmh: Option<f64>,
    /// Gusts, km/h.
    pub gust_kmh: Option<f64>,
    /// Degrees the wind comes from.
    pub wind_from: Option<f64>,
    /// Humidity, %.
    pub humidity: Option<i64>,
    /// UV index.
    pub uv: Option<f64>,
    /// The condition.
    pub code: Condition,
    /// Night.
    pub is_night: bool,
}

/// Which source a day came from (0.20.4's "BOM" and "Models").
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DaySource {
    /// BOM's forecast.
    Bom,
    /// Open-Meteo's models.
    Models,
}

impl DaySource {
    /// 0.20.4's text for it.
    pub fn as_str(self) -> &'static str {
        match self {
            DaySource::Bom => "BOM",
            DaySource::Models => "Models",
        }
    }
}

/// One day.
#[derive(Debug, Clone, PartialEq)]
pub struct Day {
    /// Local midnight of the day (ms).
    pub date: i64,
    /// Low, °C.
    pub min_c: Option<f64>,
    /// High, °C.
    pub max_c: Option<f64>,
    /// Chance of rain, %.
    pub rain_chance: Option<i64>,
    /// Least rain, mm.
    pub rain_min_mm: Option<f64>,
    /// Most rain, mm.
    pub rain_max_mm: Option<f64>,
    /// Highest UV.
    pub uv_max: Option<f64>,
    /// Strongest wind, km/h.
    pub wind_kmh: Option<f64>,
    /// Main wind direction.
    pub wind_from: Option<f64>,
    /// Lowest humidity.
    pub humidity_min: Option<i64>,
    /// Highest humidity.
    pub humidity_max: Option<i64>,
    /// Sunrise (ms).
    pub sunrise: Option<i64>,
    /// Sunset (ms).
    pub sunset: Option<i64>,
    /// The condition.
    pub code: Condition,
    /// "Partly cloudy."
    pub short: Option<String>,
    /// The forecaster's written outlook (BOM).
    pub text: Option<String>,
    /// Which source it came from.
    pub source: DaySource,
    /// When UV is 3 or more: protect from (ms).
    pub sun_protect_from: Option<i64>,
    /// … until (ms).
    pub sun_protect_to: Option<i64>,
    /// BOM's fire danger rating ("High", "Extreme"…), Australia only.
    pub fire_danger: Option<String>,
}

/// A 15-minute step of the next hour.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Quarter {
    /// Its start (ms).
    pub at: i64,
    /// Rain, mm.
    pub rain_mm: f64,
}

/// A BOM warning.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Warning {
    /// BOM's id.
    pub id: String,
    /// The full title.
    pub title: String,
    /// The short title.
    pub short: String,
    /// cyclone, storm, flood, fire, heat, wind, marine, cold, tsunami or other.
    pub kind: String,
    /// "major" or "minor" as BOM sends it.
    pub level: String,
    /// Issued (ms).
    pub issued: Option<i64>,
    /// Expires (ms).
    pub expires: Option<i64>,
    /// "new", "update"…
    pub phase: Option<String>,
    /// The full text, fetched when the warning is opened.
    pub message: Option<String>,
    /// The state.
    pub area: Option<String>,
}

/// Air quality and pollen.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Air {
    /// The US AQI Open-Meteo works out.
    pub index: Option<i64>,
    /// PM2.5, µg/m³.
    pub pm25: Option<f64>,
    /// PM10, µg/m³.
    pub pm10: Option<f64>,
    /// Ozone, µg/m³.
    pub ozone: Option<f64>,
    /// Grass pollen (grains/m³), Europe only.
    pub pollen_grass: Option<f64>,
    /// Tree pollen (birch, alder, olive).
    pub pollen_tree: Option<f64>,
    /// Weed pollen (mugwort, ragweed).
    pub pollen_weed: Option<f64>,
}

/// The weather for one place.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Weather {
    /// The place's id.
    pub place_id: String,
    /// When it was fetched (ms).
    pub fetched_at: i64,
    /// Right now.
    pub now: Option<Now>,
    /// Up to 48 hours from an hour ago.
    pub hours: Vec<Hour>,
    /// Up to 14 days from today.
    pub days: Vec<Day>,
    /// The next hour in 15-minute steps.
    pub next_hour: Vec<Quarter>,
    /// Warnings, most serious first.
    pub warnings: Vec<Warning>,
    /// Air quality and pollen.
    pub air: Option<Air>,
    /// Where each part came from.
    pub credits: Vec<String>,
    /// Sources that failed this time (their words).
    pub problems: Vec<String>,
    /// The place's time zone used ("Australia/Brisbane"; "UTC" when none is known).
    pub zone: String,
}

impl Weather {
    /// Nothing to show yet: no conditions, no hours, no days.
    pub fn is_empty(&self) -> bool {
        self.now.is_none() && self.hours.is_empty() && self.days.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn conditions() {
        assert_eq!(Condition::from_bom(Some("sunny")), Condition::Clear);
        assert_eq!(
            Condition::from_bom(Some(" Heavy_Shower ")),
            Condition::HeavyRain
        );
        assert_eq!(Condition::from_bom(None), Condition::Unknown);
        assert_eq!(Condition::from_wmo(Some(95)), Condition::Storm);
        assert_eq!(Condition::from_wmo(Some(99)), Condition::Hail);
        assert_eq!(Condition::from_wmo(None), Condition::Unknown);
        assert_eq!(Condition::Clear.words(false), "Sunny");
        assert_eq!(Condition::Clear.words(true), "Clear");
        assert_eq!(Condition::Hail.words(false), "Storms with hail");
        assert_eq!(Condition::Unknown.words(false), "–");
        assert!(Weather::default().is_empty());
        assert_eq!(DaySource::Models.as_str(), "Models");
    }
}
