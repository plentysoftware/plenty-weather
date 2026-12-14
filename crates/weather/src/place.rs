//! Places the weather is shown for (0.20.4's `Place` and `Places`): kept in order in `files/places.json` as
//! `[{id, name, area, lat, lon, mine, geohash, tz}]`; My location has the id `mine` and is always first. Places are
//! Weather's records: always private, and the weather itself is never part of them.

use serde_json::{Map, Value};

use crate::geo;
use crate::json::{num, opt_bool, opt_f64, opt_string, opt_text, take, to_android};

/// My location's id.
pub const MINE: &str = "mine";
/// The recycle bin kind for a removed place (its JSON is the bin entry's data).
pub const BIN_KIND: &str = "weather_place";
/// The longest name kept.
pub const MAX_NAME: usize = 80;
/// The longest area kept.
pub const MAX_AREA: usize = 120;
/// The most places taken from a file or another phone.
pub const MAX_PLACES: usize = 200;
/// Two spots closer than this (km) are the same place.
pub const SAME_KM: f64 = 2.0;
/// My location moves when the phone has moved more than this (km).
pub const MOVED_KM: f64 = 2.0;
/// A position from the last half hour is used straight away (ms).
pub const RECENT_FIX_MS: i64 = 30 * 60_000;
/// Failing a fresh one, a position from the last day (ms).
pub const OLD_FIX_MS: i64 = 24 * 3_600_000;
/// Naming a new place gives up after this (ms) and tries again on the next open.
pub const NAMING_MS: i64 = 6_000;

/// A place.
#[derive(Debug, Clone, PartialEq)]
pub struct Place {
    /// Its id (a UUID, `om-…` from Open-Meteo's search, or `mine`).
    pub id: String,
    /// "Bohle Plains"
    pub name: String,
    /// "QLD 4817", "Victoria, Australia": the line under the name.
    pub area: String,
    /// Latitude.
    pub lat: f64,
    /// Longitude.
    pub lon: f64,
    /// My location, which follows the phone.
    pub mine: bool,
    /// BOM's geohash for it (Australia only), looked up once and kept.
    pub geohash: Option<String>,
    /// "Australia/Brisbane", learned from Open-Meteo.
    pub timezone: Option<String>,
}

impl Place {
    /// A place at a spot (not yet added).
    pub fn new(id: &str, name: &str, area: &str, lat: f64, lon: f64) -> Place {
        Place {
            id: id.into(),
            name: name.into(),
            area: area.into(),
            lat,
            lon,
            mine: false,
            geohash: None,
            timezone: None,
        }
    }

    /// In Australia (BOM's forecasts, warnings and radar).
    pub fn in_australia(&self) -> bool {
        geo::in_australia(self.lat, self.lon)
    }

    /// 0.20.4's JSON: `{id, name, area, lat, lon, mine, geohash, tz}` (geohash and tz null when unknown).
    pub fn to_json(&self) -> Value {
        let mut o = Map::new();
        o.insert("id".into(), Value::from(self.id.clone()));
        o.insert("name".into(), Value::from(self.name.clone()));
        o.insert("area".into(), Value::from(self.area.clone()));
        o.insert("lat".into(), num(self.lat));
        o.insert("lon".into(), num(self.lon));
        o.insert("mine".into(), Value::from(self.mine));
        o.insert(
            "geohash".into(),
            self.geohash.clone().map_or(Value::Null, Value::from),
        );
        o.insert(
            "tz".into(),
            self.timezone.clone().map_or(Value::Null, Value::from),
        );
        Value::Object(o)
    }

    /// A place from JSON, checked (0.20.4's `Places.fromJson`): needs a real spot; a blank id gets `new_id()`;
    /// the name cut to 80 characters (blank: the coordinates), the area to 120, the geohash to 9 letters and digits.
    pub fn from_json(v: &Value, new_id: &mut dyn FnMut() -> String) -> Option<Place> {
        let o = v.as_object()?;
        let lat = opt_f64(o, "lat")?;
        let lon = opt_f64(o, "lon")?;
        if !geo::valid(lat, lon) {
            return None;
        }
        let id = opt_string(o, "id");
        let name = take(&opt_string(o, "name"), MAX_NAME);
        Some(Place {
            id: if id.trim().is_empty() { new_id() } else { id },
            name: if name.trim().is_empty() {
                geo::describe(lat, lon)
            } else {
                name
            },
            area: take(&opt_string(o, "area"), MAX_AREA),
            lat,
            lon,
            mine: opt_bool(o, "mine", false),
            geohash: opt_text(o, "geohash")
                .map(|g| g.chars().filter(|c| c.is_alphanumeric()).take(9).collect()),
            timezone: opt_text(o, "tz"),
        })
    }

    /// A removed place's recycle bin data (its JSON as text). My location never goes to the bin.
    pub fn bin_data(&self) -> Option<String> {
        if self.mine {
            None
        } else {
            Some(to_android(&self.to_json()))
        }
    }
}

/// Reads `places.json` (a JSON array). Anything broken gives no places, as 0.20.4.
pub fn read_list(text: &str, new_id: &mut dyn FnMut() -> String) -> Vec<Place> {
    match serde_json::from_str::<Value>(text) {
        Ok(Value::Array(a)) => a
            .iter()
            .filter_map(|v| Place::from_json(v, new_id))
            .collect(),
        _ => Vec::new(),
    }
}

/// Writes `places.json` exactly as 0.20.4 (`JSONArray.toString()`).
pub fn write_list(places: &[Place]) -> String {
    to_android(&Value::Array(places.iter().map(Place::to_json).collect()))
}

/// What makes your places yours (which, in what order, named what, where; My location isn't synced): only a
/// change to this counts as a change to send, not a time zone or BOM place learned along the way.
pub fn signature(list: &[Place]) -> String {
    list.iter()
        .filter(|p| !p.mine)
        .map(|p| {
            format!(
                "{};{};{};{};{}",
                p.id,
                p.name,
                p.area,
                crate::json::java_number(p.lat),
                crate::json::java_number(p.lon)
            )
        })
        .collect::<Vec<_>>()
        .join("|")
}

/// What adding did.
#[derive(Debug, Clone, PartialEq)]
pub enum Added {
    /// Added (as this place, with its id).
    New(Place),
    /// The same spot (within 2 km) was already there: this one.
    Already(Place),
}

/// Adds a place (0.20.4's `Places.add`): the same spot twice (within 2 km) isn't added again (My location aside);
/// My location gets the id `mine` and goes first, replacing any old one; a place with no id gets `new_id()`.
pub fn add(list: &mut Vec<Place>, p: Place, new_id: &mut dyn FnMut() -> String) -> Added {
    if !p.mine {
        if let Some(same) = list
            .iter()
            .find(|o| !o.mine && geo::km(o.lat, o.lon, p.lat, p.lon) < SAME_KM)
        {
            return Added::Already(same.clone());
        }
    }
    let mut added = p;
    if added.mine {
        added.id = MINE.into();
        list.retain(|o| !o.mine);
        list.insert(0, added.clone());
    } else {
        if added.id.trim().is_empty() {
            added.id = new_id();
        }
        list.push(added.clone());
    }
    Added::New(added)
}

/// Replaces the place with the same id.
pub fn update(list: &mut [Place], p: &Place) {
    for o in list.iter_mut() {
        if o.id == p.id {
            *o = p.clone();
        }
    }
}

/// Removes a place; gives its recycle bin data (none for My location). Its kept weather is forgotten by the caller.
pub fn remove(list: &mut Vec<Place>, id: &str) -> Option<String> {
    let gone = list.iter().find(|p| p.id == id).cloned()?;
    list.retain(|p| p.id != id);
    gone.bin_data()
}

/// Moves a place from one spot in the list to another (nothing happens when either is out of range).
pub fn move_place(list: &mut Vec<Place>, from: usize, to: usize) {
    if from >= list.len() || to >= list.len() {
        return;
    }
    let p = list.remove(from);
    list.insert(to, p);
}

/// Brings a place back from the recycle bin (its JSON), added as usual; `None` when the data isn't a place.
pub fn restore(
    list: &mut Vec<Place>,
    data: &str,
    new_id: &mut dyn FnMut() -> String,
) -> Option<Added> {
    let v: Value = serde_json::from_str(data).ok()?;
    let p = Place::from_json(&v, new_id)?;
    Some(add(list, p, new_id))
}

/// Whether My location should move: the phone moved more than 2 km from it.
pub fn mine_moved(mine: &Place, lat: f64, lon: f64) -> bool {
    geo::km(mine.lat, mine.lon, lat, lon) >= MOVED_KM
}

/// The line under the top bar's title: "My location · 1 of 3", "2 of 3", or the place's area when it's the only one.
pub fn position_line(places: &[Place], showing: usize) -> String {
    let Some(p) = places.get(showing) else {
        return String::new();
    };
    if places.len() < 2 {
        return p.area.clone();
    }
    let i = (showing + 1).to_string();
    let n = places.len().to_string();
    if p.mine {
        crate::words::fill("w_mine_one_of", &[&i, &n])
    } else {
        crate::words::fill("w_one_of", &[&i, &n])
    }
}

/// The place showing, kept in range (the setting `selected` is an index).
pub fn showing(selected: i64, count: usize) -> usize {
    if count == 0 {
        return 0;
    }
    usize::try_from(selected.max(0)).unwrap_or(0).min(count - 1)
}

/// Share with someone: `geo:-19.31000,146.69000?q=-19.31000,146.69000(Bohle%20Plains)`, read by every map app.
pub fn geo_link(p: &Place) -> String {
    let at = format!(
        "{},{}",
        crate::json::fixed(p.lat, 5),
        crate::json::fixed(p.lon, 5)
    );
    let name = p.name.replace(['(', ')'], "");
    format!(
        "geo:{at}?q={at}({})",
        crate::bom::enc(&name).replace('+', "%20")
    )
}

/// What the share sheet sends: the name (and area), the `geo:` link and an OpenStreetMap link anyone can open.
pub fn share_text(p: &Place) -> String {
    let f = |v: f64| crate::json::fixed(v, 5);
    let first = if p.area.trim().is_empty() {
        p.name.clone()
    } else {
        format!("{}, {}", p.name, p.area)
    };
    [
        first,
        geo_link(p),
        format!(
            "https://www.openstreetmap.org/?mlat={}&mlon={}#map=12/{}/{}",
            f(p.lat),
            f(p.lon),
            f(p.lat),
            f(p.lon)
        ),
    ]
    .join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::maplinks;
    use serde_json::json;

    fn ids() -> impl FnMut() -> String {
        let mut n = 0;
        move || {
            n += 1;
            format!("id{n}")
        }
    }

    #[test]
    fn json_both_ways() {
        let mut p = Place::new("p1", "Bohle Plains", "QLD 4817", -19.31, 146.0);
        p.timezone = Some("Australia/Brisbane".into());
        assert_eq!(
            to_android(&p.to_json()),
            r#"{"id":"p1","name":"Bohle Plains","area":"QLD 4817","lat":-19.31,"lon":146,"mine":false,"geohash":null,"tz":"Australia\/Brisbane"}"#
        );
        let back = Place::from_json(&p.to_json(), &mut ids()).unwrap();
        assert_eq!(back, p);
        let mut new = ids();
        let odd = Place::from_json(
            &json!({"lat": "-19.3", "lon": 146.7, "name": " ", "geohash": "rk8-64u!fxyzab", "mine": true}),
            &mut new,
        )
        .unwrap();
        assert_eq!(odd.id, "id1");
        assert_eq!(odd.name, "19.30° S, 146.70° E");
        assert_eq!(odd.geohash.as_deref(), Some("rk864ufxy"));
        assert!(odd.mine);
        assert!(Place::from_json(&json!({"lat": 0, "lon": 0}), &mut new).is_none());
        assert!(Place::from_json(&json!({"lat": 1}), &mut new).is_none());
        assert!(Place::from_json(&json!([1]), &mut new).is_none());
        let long = Place::from_json(
            &json!({"lat": 1, "lon": 1, "name": "x".repeat(200), "area": "y".repeat(200)}),
            &mut new,
        )
        .unwrap();
        assert_eq!((long.name.len(), long.area.len()), (80, 120));
    }

    #[test]
    fn the_list() {
        let mut new = ids();
        assert!(read_list("broken", &mut new).is_empty());
        assert!(read_list("{}", &mut new).is_empty());
        let mut list = read_list(
            r#"[{"id":"a","name":"Cairns","area":"QLD","lat":-16.92,"lon":145.77,"mine":false,"geohash":null,"tz":null},{"lat":"x"}]"#,
            &mut new,
        );
        assert_eq!(list.len(), 1);
        // the same spot again isn't added
        let again = add(
            &mut list,
            Place::new("", "Cairns City", "", -16.925, 145.775),
            &mut new,
        );
        assert!(matches!(again, Added::Already(ref p) if p.id == "a"));
        let added = add(
            &mut list,
            Place::new("", "Townsville", "QLD", -19.26, 146.81),
            &mut new,
        );
        assert!(matches!(added, Added::New(ref p) if p.id == "id1"));
        // My location goes first, as "mine"
        let mut mine = Place::new("x", "My location", "", -16.92, 145.77);
        mine.mine = true;
        add(&mut list, mine.clone(), &mut new);
        assert_eq!(list[0].id, MINE);
        add(&mut list, mine, &mut new);
        assert_eq!(list.iter().filter(|p| p.mine).count(), 1);
        assert_eq!(list.len(), 3);
        move_place(&mut list, 2, 1);
        assert_eq!(list[1].name, "Townsville");
        move_place(&mut list, 9, 0);
        let sig = signature(&list);
        assert_eq!(
            sig,
            "id1;Townsville;QLD;-19.26;146.81|a;Cairns;QLD;-16.92;145.77"
        );
        let bin = remove(&mut list, "id1").unwrap();
        assert!(remove(&mut list, MINE).is_none());
        assert_eq!(list.len(), 1);
        restore(&mut list, &bin, &mut new).unwrap();
        assert_eq!(list.last().unwrap().name, "Townsville");
        assert!(restore(&mut list, "nope", &mut new).is_none());
        let text = write_list(&list);
        assert_eq!(read_list(&text, &mut new), list);
        let mut p = list[0].clone();
        p.timezone = Some("Australia/Brisbane".into());
        update(&mut list, &p);
        assert_eq!(list[0].timezone.as_deref(), Some("Australia/Brisbane"));
    }

    #[test]
    fn lines_and_moving() {
        let mut mine = Place::new(MINE, "My location", "QLD 4817", -19.31, 146.73);
        mine.mine = true;
        let list = vec![
            mine.clone(),
            Place::new("a", "Cairns", "QLD", -16.9, 145.7),
            Place::new("b", "Hobart", "TAS", -42.9, 147.3),
        ];
        assert_eq!(position_line(&list, 0), "My location · 1 of 3");
        assert_eq!(position_line(&list, 1), "2 of 3");
        assert_eq!(position_line(&list[..1], 0), "QLD 4817");
        assert_eq!(position_line(&list, 7), "");
        assert_eq!(showing(9, 3), 2);
        assert_eq!(showing(-1, 3), 0);
        assert_eq!(showing(5, 0), 0);
        assert!(!mine_moved(&mine, -19.311, 146.731));
        assert!(mine_moved(&mine, -19.4, 146.73));
    }

    #[test]
    fn a_shared_place_comes_back_whole() {
        let p = Place::new(
            "x",
            "Magnetic Island (Picnic Bay)",
            "QLD",
            -19.17865,
            146.84321,
        );
        let geo = geo_link(&p);
        assert_eq!(
            geo,
            "geo:-19.17865,146.84321?q=-19.17865,146.84321(Magnetic%20Island%20Picnic%20Bay)"
        );
        let back = maplinks::parse(&geo).unwrap();
        assert!((back.0 + 19.17865).abs() < 1e-5 && (back.1 - 146.84321).abs() < 1e-5);
        assert_eq!(
            maplinks::label(&geo).as_deref(),
            Some("Magnetic Island Picnic Bay")
        );
        let text = share_text(&p);
        assert!(text.starts_with("Magnetic Island (Picnic Bay), QLD\n"));
        assert!(text.contains("https://www.openstreetmap.org/?mlat=-19.17865&mlon=146.84321#map=12/-19.17865/146.84321"));
    }
}
