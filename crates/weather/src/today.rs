//! Today's forecast for other Plenty apps (0.20.4's `TodayProvider` and `Today`): Plenty Clock reads it aloud when a
//! morning alarm stops. One row for the first place, from the last forecast kept (nothing is fetched), or no rows
//! when there's no forecast or Settings › Privacy and security › Share today's forecast is off. Plenty Core's shell
//! serves the row through the signature-guarded door; the authority, path, permission, type and columns stay
//! exactly as they are, so Kotlin and Rust apps read it the same.

use crate::model::{Condition, Weather};
use crate::place::Place;

/// The door's authority (the app id and ".today"; the debug build's is `org.plentysoftware.weather.debug.today`).
pub const AUTHORITY: &str = "org.plentysoftware.weather.today";
/// Its one path.
pub const PATH: &str = "today";
/// The signature permission that guards it.
pub const PERMISSION: &str = "org.plentysoftware.permission.SHARE_TODAY";
/// Its type.
pub const MIME: &str = "vnd.android.cursor.item/vnd.org.plentysoftware.today";
/// The columns, in order.
pub const COLUMNS: [&str; 9] = [
    "place", "temp", "high", "low", "rain", "summary", "unit", "updated", "warning",
];

/// A cell: text, a whole number, or nothing (null).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Cell {
    /// Text.
    Text(String),
    /// A whole number.
    Int(i64),
    /// Null.
    Null,
}

/// The row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    /// The place's name.
    pub place: String,
    /// Now's temperature (or the first hour's), whole degrees.
    pub temp: Option<i64>,
    /// Today's high.
    pub high: Option<i64>,
    /// Today's low.
    pub low: Option<i64>,
    /// Today's chance of rain, 0–100.
    pub rain: Option<i64>,
    /// A few lowercase words ("partly cloudy").
    pub summary: Option<String>,
    /// "C" or "F".
    pub unit: String,
    /// When the weather was measured or fetched (ms).
    pub updated: i64,
    /// BOM's most serious warning's title, if any.
    pub warning: Option<String>,
}

impl Row {
    /// A column's cell (`None` for a column the door doesn't have).
    pub fn cell(&self, column: &str) -> Option<Cell> {
        let int = |v: Option<i64>| v.map_or(Cell::Null, Cell::Int);
        let text = |v: &Option<String>| v.clone().map_or(Cell::Null, Cell::Text);
        Some(match column {
            "place" => Cell::Text(self.place.clone()),
            "temp" => int(self.temp),
            "high" => int(self.high),
            "low" => int(self.low),
            "rain" => int(self.rain),
            "summary" => text(&self.summary),
            "unit" => Cell::Text(self.unit.clone()),
            "updated" => Cell::Int(self.updated),
            "warning" => text(&self.warning),
            _ => return None,
        })
    }
}

/// The columns asked for that the door has, in the order asked; all of them when none are asked for (or none
/// known), as 0.20.4.
pub fn projection(asked: Option<&[&str]>) -> Vec<&'static str> {
    let picked: Vec<&'static str> = asked
        .unwrap_or_default()
        .iter()
        .filter_map(|a| COLUMNS.iter().copied().find(|c| c == a))
        .collect();
    if picked.is_empty() {
        COLUMNS.to_vec()
    } else {
        picked
    }
}

/// Whether a query's path is the door's (`/today` exactly).
pub fn is_door_path(segments: &[&str]) -> bool {
    segments == [PATH]
}

/// The row for `place` (the first place) and its kept weather, or `None` (sharing off, nothing yet).
pub fn row(
    sharing: bool,
    place: Option<&Place>,
    weather: Option<&Weather>,
    fahrenheit: bool,
) -> Option<Row> {
    if !sharing {
        return None;
    }
    let place = place?;
    let w = weather?;
    if w.is_empty() {
        return None;
    }
    let day = w.days.first();
    let now = w.now.as_ref();
    let t = |c: Option<f64>| {
        c.map(|c| crate::json::round(if fahrenheit { c * 9.0 / 5.0 + 32.0 } else { c }))
    };
    let code = now
        .map(|n| n.code)
        .filter(|c| *c != Condition::Unknown)
        .or(day.map(|d| d.code))
        .unwrap_or(Condition::Unknown);
    Some(Row {
        place: place.name.clone(),
        temp: t(now
            .and_then(|n| n.temp_c)
            .or_else(|| w.hours.first().and_then(|h| h.temp_c))),
        high: t(day.and_then(|d| d.max_c)),
        low: t(day.and_then(|d| d.min_c)),
        rain: day.and_then(|d| d.rain_chance).map(|r| r.clamp(0, 100)),
        summary: if code == Condition::Unknown {
            None
        } else {
            Some(code.words(now.is_some_and(|n| n.is_night)).to_lowercase())
        },
        unit: if fahrenheit { "F" } else { "C" }.into(),
        updated: now
            .and_then(|n| n.observed_at)
            .filter(|t| *t > 0)
            .unwrap_or(w.fetched_at),
        warning: w.warnings.first().map(|x| x.title.clone()),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Day, DaySource, Now, Warning};

    fn place() -> Place {
        Place::new("p", "Bohle Plains", "QLD 4817", -19.31, 146.73)
    }

    fn now(temp: Option<f64>) -> Now {
        Now {
            temp_c: temp,
            code: Condition::PartlyCloudy,
            observed_at: Some(1_700_000_000_000),
            ..Now::default()
        }
    }

    fn day(min: Option<f64>, rain: Option<i64>) -> Day {
        Day {
            date: 0,
            min_c: min,
            max_c: Some(33.0),
            rain_chance: rain,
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
            short: None,
            text: None,
            source: DaySource::Bom,
            sun_protect_from: None,
            sun_protect_to: None,
            fire_danger: None,
        }
    }

    fn weather(now: Option<Now>, days: Vec<Day>, warnings: Vec<Warning>) -> Weather {
        Weather {
            place_id: "p".into(),
            fetched_at: 1_699_999_000_000,
            now,
            days,
            warnings,
            ..Weather::default()
        }
    }

    #[test]
    fn one_row_in_celsius() {
        let w = weather(
            Some(now(Some(31.4))),
            vec![day(Some(24.0), Some(70))],
            vec![],
        );
        let r = row(true, Some(&place()), Some(&w), false).unwrap();
        assert_eq!(r.cell("place"), Some(Cell::Text("Bohle Plains".into())));
        assert_eq!(
            (r.temp, r.high, r.low, r.rain),
            (Some(31), Some(33), Some(24), Some(70))
        );
        assert_eq!(r.summary.as_deref(), Some("partly cloudy"));
        assert_eq!(r.unit, "C");
        assert_eq!(r.updated, 1_700_000_000_000);
        assert_eq!(r.cell("warning"), Some(Cell::Null));
        assert!(COLUMNS.iter().all(|c| r.cell(c).is_some()));
        assert_eq!(r.cell("other"), None);
    }

    #[test]
    fn fahrenheit_and_a_warning() {
        let x = Warning {
            id: "w1".into(),
            title: "Severe Thunderstorm Warning for Townsville".into(),
            ..Warning::default()
        };
        let w = weather(
            Some(now(Some(31.4))),
            vec![day(Some(24.0), Some(70))],
            vec![x],
        );
        let r = row(true, Some(&place()), Some(&w), true).unwrap();
        assert_eq!((r.temp, r.high, r.low), (Some(89), Some(91), Some(75)));
        assert_eq!(r.unit, "F");
        assert_eq!(
            r.warning.as_deref(),
            Some("Severe Thunderstorm Warning for Townsville")
        );
    }

    #[test]
    fn missing_parts_are_null_not_wrong() {
        let w = weather(None, vec![day(None, None)], vec![]);
        let r = row(true, Some(&place()), Some(&w), false).unwrap();
        assert_eq!((r.temp, r.low, r.rain), (None, None, None));
        assert_eq!(r.summary.as_deref(), Some("storms"));
        assert_eq!(r.updated, 1_699_999_000_000);
        assert_eq!(
            row(
                true,
                Some(&place()),
                Some(&weather(None, vec![], vec![])),
                false
            ),
            None
        );
        assert_eq!(row(false, Some(&place()), Some(&w), false), None);
        assert_eq!(row(true, None, Some(&w), false), None);
        let wet = weather(Some(now(None)), vec![day(None, Some(140))], vec![]);
        assert_eq!(
            row(true, Some(&place()), Some(&wet), false).unwrap().rain,
            Some(100)
        );
    }

    #[test]
    fn the_door() {
        assert_eq!(projection(None), COLUMNS.to_vec());
        assert_eq!(
            projection(Some(&["temp", "nope", "place"])),
            vec!["temp", "place"]
        );
        assert_eq!(projection(Some(&["nope"])), COLUMNS.to_vec());
        assert!(is_door_path(&["today"]));
        assert!(!is_door_path(&["today", "x"]));
        assert_eq!(AUTHORITY, "org.plentysoftware.weather.today");
    }
}
