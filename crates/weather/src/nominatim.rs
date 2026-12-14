//! OpenStreetMap's Nominatim (nominatim.openstreetmap.org): a name for a point outside Australia, where BOM has no
//! place (0.20.4 asked Android's geocoder, which the Rust app can't reach). Asked only while Going online ›
//! OpenStreetMap is on, at most once a second (Nominatim's rule), with a User-Agent naming the app and where its code
//! is. The name is kept with the place, so a point is asked about once. The address and the reader only.

use serde_json::{Map, Value};

use crate::json::opt_text;

/// Nominatim's server.
pub const SERVER: &str = "https://nominatim.openstreetmap.org";
/// The least time between two requests (Nominatim's usage policy: one a second at most).
pub const GAP_MS: u64 = 1000;

/// The reverse look-up for a point (coordinates to 4 decimals, about 10 m; zoom 10 asks for the town or city).
pub fn reverse_url(lat: f64, lon: f64) -> String {
    format!("{SERVER}/reverse?format=jsonv2&lat={lat:.4}&lon={lon:.4}&zoom=10&accept-language=en")
}

/// The User-Agent Nominatim is sent: the app, its version and its code (Nominatim asks for an honest one).
pub fn user_agent(version: &str) -> String {
    format!("PlentyWeather/{version} (+https://github.com/plentysoftware/plenty-weather)")
}

/// The name and area for a point from Nominatim's answer, as 0.20.4 made them from the geocoder: the town or city
/// (else the district, county or state), and under it the state and country ("England, United Kingdom"). None for
/// an error ("Unable to geocode" out at sea) or an answer that isn't one.
pub fn parse_reverse(json: &str) -> Option<(String, String)> {
    let root = match serde_json::from_str::<Value>(json).ok()? {
        Value::Object(o) => o,
        _ => return None,
    };
    if root.contains_key("error") {
        return None;
    }
    let empty = Map::new();
    let a = root
        .get("address")
        .and_then(Value::as_object)
        .unwrap_or(&empty);
    let name = [
        "city",
        "town",
        "village",
        "municipality",
        "hamlet",
        "suburb",
        "city_district",
        "district",
        "county",
        "state_district",
        "state",
        "region",
    ]
    .iter()
    .find_map(|k| opt_text(a, k))
    .or_else(|| opt_text(&root, "name"))?;
    let mut area: Vec<String> = Vec::new();
    for k in ["state", "country"] {
        if let Some(v) = opt_text(a, k) {
            if v != name && !area.contains(&v) {
                area.push(v);
            }
        }
    }
    Some((name.trim().to_string(), area.join(", ")))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn vector(name: &str) -> String {
        let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/vectors")
            .join(name);
        std::fs::read_to_string(p).unwrap()
    }

    #[test]
    fn the_address_asks_for_a_town_in_english() {
        assert_eq!(
            reverse_url(51.5, -0.12),
            "https://nominatim.openstreetmap.org/reverse?format=jsonv2&lat=51.5000&lon=-0.1200&zoom=10&accept-language=en"
        );
        assert!(user_agent("0.21.0").contains("github.com/plentysoftware/plenty-weather"));
    }

    #[test]
    fn real_answers_are_read() {
        assert_eq!(
            parse_reverse(&vector("osm-reverse-london.json")),
            Some(("Greater London".into(), "England, United Kingdom".into()))
        );
        assert_eq!(
            parse_reverse(&vector("osm-reverse-queenstown.json")),
            Some((
                "Queenstown-Lakes District".into(),
                "Otago, New Zealand".into()
            ))
        );
        assert_eq!(parse_reverse(&vector("osm-reverse-sea.json")), None);
    }

    #[test]
    fn odd_answers_give_nothing() {
        assert_eq!(parse_reverse(""), None);
        assert_eq!(parse_reverse("[]"), None);
        assert_eq!(parse_reverse("{\"address\":{}}"), None);
        assert_eq!(
            parse_reverse("{\"name\":\"Somewhere\",\"address\":{\"country\":\"Somewhere\"}}"),
            Some(("Somewhere".into(), String::new()))
        );
    }
}
