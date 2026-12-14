//! The today door Plenty Clock reads (`content://org.plentysoftware.weather.today/today`, behind the signature
//! permission `SHARE_TODAY`): one row for the first place from the last forecast kept (nothing is fetched), 0.20.4's
//! columns exactly, so Clock 0.20.4 and the new Clock read it unchanged. No rows when there's no forecast or Share
//! today's forecast is off.

use plenty_shell::table::{Cell, Table};
use weather::today;

use crate::keep::Kept;

/// The table for a path (`today`), or None for any other path. `fahrenheit` is Format's temperature.
pub fn table(k: &Kept, path: &str, fahrenheit: bool, now_ms: i64) -> Option<Table> {
    let p = path.trim_matches('/');
    if !today::is_door_path(&[p]) {
        return None;
    }
    let mut table = Table::new(&today::COLUMNS);
    let first = k.places.first();
    let wx = first.and_then(|p| crate::fetch::kept_weather(k, p, now_ms));
    if let Some(row) = today::row(
        k.settings.bool("share_today"),
        first,
        wx.as_ref(),
        fahrenheit,
    ) {
        let cells = today::COLUMNS
            .iter()
            .map(|c| match row.cell(c) {
                Some(today::Cell::Text(t)) => Cell::Text(t),
                Some(today::Cell::Int(i)) => Cell::Int(i),
                _ => Cell::Null,
            })
            .collect();
        let _ = table.row(cells);
    }
    Some(table)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fake::{vector, MONDAY};
    use weather::forecast::Raw;
    use weather::place::Place;

    #[test]
    fn the_first_places_forecast_with_0204s_columns() {
        let d = tempfile::tempdir().unwrap();
        let mut k = Kept::open(Some(d.path()), MONDAY);
        let empty = table(&k, "today", false, MONDAY).unwrap();
        assert_eq!(empty.columns(), today::COLUMNS);
        assert!(empty.rows().is_empty());
        k.places
            .push(Place::new("l", "London", "England", 51.5, -0.12));
        k.keep_raw(
            "l",
            &Raw {
                om: Some(vector("om-forecast-london.json")),
                fetched_at: MONDAY,
                ..Raw::default()
            },
        );
        let t = table(&k, "/today", false, MONDAY).unwrap();
        assert_eq!(t.rows().len(), 1);
        assert_eq!(t.rows()[0][0], Cell::Text("London".into()));
        assert_eq!(t.rows()[0][6], Cell::Text("C".into()));
        assert!(table(&k, "due", false, MONDAY).is_none());
        k.settings
            .set("share_today", &serde_json::json!(false))
            .unwrap();
        assert!(table(&k, "today", false, MONDAY).unwrap().rows().is_empty());
    }
}
