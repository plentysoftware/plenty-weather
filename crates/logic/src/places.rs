//! Places (0.20.4's `Places`, `PlacesActivity` and `PlaceAdder`): searching BOM's places and the world's at the same
//! time; a point named after BOM's nearest place in Australia (else its coordinates); map links and shared text;
//! My location, which follows the phone; removing to the bin; the order. Each change is noted for sync.

use serde_json::Value;
use weather::bom;
use weather::geo;
use weather::json::{opt_f64, opt_text};
use weather::maplinks;
use weather::place::{self, Added, Place};

use crate::keep::{new_id, Kept};
use crate::phone::Phone;
use crate::{fill, w};

/// Searches BOM's places (in Australia) and the world's (Open-Meteo) side by side, then each BOM place's point all
/// at once. The same place from both is shown once. Fewer than 2 letters searches nothing.
pub fn search(phone: &dyn Phone, text: &str) -> Result<Vec<Place>, String> {
    let q = text.trim();
    if q.chars().count() < 2 {
        return Ok(Vec::new());
    }
    let urls = vec![bom::search_url(q), weather::openmeteo::search_url(q)];
    let got = phone.fetch_all(&urls, &|_| {});
    let mut it = got.into_iter();
    let bom_answer = it.next().and_then(Result::ok);
    let world = it.next();
    let found: Vec<bom::Found> = bom_answer
        .as_deref()
        .map(bom::parse_search)
        .unwrap_or_default()
        .into_iter()
        .take(8)
        .collect();
    let points: Vec<String> = found
        .iter()
        .map(|f| format!("{}/locations/{}", bom::API, six(&f.geohash)))
        .collect();
    let located = phone.fetch_all(&points, &|_| {});
    let mut out: Vec<Place> = Vec::new();
    for (f, at) in found.iter().zip(located) {
        let (glat, glon) = geo::decode_geohash(&f.geohash);
        let data = at
            .ok()
            .and_then(|t| serde_json::from_str::<Value>(&t).ok())
            .and_then(|v| v.get("data").and_then(Value::as_object).cloned());
        let lat = data
            .as_ref()
            .and_then(|d| opt_f64(d, "latitude"))
            .unwrap_or(glat);
        let lon = data
            .as_ref()
            .and_then(|d| opt_f64(d, "longitude"))
            .unwrap_or(glon);
        let mut p = Place::new("", &f.name, &bom_area(f), lat, lon);
        p.geohash = Some(f.geohash.clone());
        p.timezone = data.as_ref().and_then(|d| opt_text(d, "timezone"));
        out.push(p);
    }
    let world_failed = world.as_ref().is_some_and(Result::is_err);
    for p in world
        .and_then(Result::ok)
        .map(|t| weather::openmeteo::parse_search(&t))
        .unwrap_or_default()
    {
        out.push(p);
    }
    let mut seen: Vec<String> = Vec::new();
    out.retain(|p| {
        let key = format!(
            "{}|{}|{}",
            p.name.to_lowercase(),
            (p.lat * 20.0) as i64,
            (p.lon * 20.0) as i64
        );
        if seen.contains(&key) {
            false
        } else {
            seen.push(key);
            true
        }
    });
    if out.is_empty() && bom_answer.is_none() && world_failed {
        return Err(w("w_why_no_internet"));
    }
    Ok(out)
}

fn six(g: &str) -> String {
    g.chars().take(6).collect()
}

fn bom_area(f: &bom::Found) -> String {
    match &f.postcode {
        Some(pc) => format!("{} {pc}", f.state),
        None => f.state.clone(),
    }
}

/// Names a point (0.20.4's `Here.named`): BOM's nearest place in Australia (its name, state and geohash), else
/// OpenStreetMap's name for it (Nominatim, only while `osm`, Going online › OpenStreetMap, is on; 0.20.4 asked the
/// phone's geocoder), else its coordinates. `label` is a name from a map link, kept with the place it's in under it.
pub fn name_point(phone: &dyn Phone, lat: f64, lon: f64, label: Option<&str>, osm: bool) -> Place {
    let mut geohash = None;
    let named: Option<(String, String)> = if geo::in_australia(lat, lon) {
        phone
            .fetch(&bom::nearest_url(lat, lon))
            .ok()
            .and_then(|t| bom::parse_search(&t).into_iter().next())
            .map(|n| {
                geohash = Some(n.geohash);
                (n.name, n.state)
            })
    } else {
        None
    };
    let named = named.or_else(|| {
        if osm {
            phone
                .fetch_nominatim(&weather::nominatim::reverse_url(lat, lon))
                .ok()
                .and_then(|t| weather::nominatim::parse_reverse(&t))
        } else {
            None
        }
    });
    let name = label
        .map(str::to_string)
        .or_else(|| named.as_ref().map(|n| n.0.clone()))
        .unwrap_or_else(|| geo::describe(lat, lon));
    let area = match (&named, label) {
        (Some(n), Some(l)) if !n.0.eq_ignore_ascii_case(l) => n.0.clone(),
        (Some(_), Some(_)) => String::new(),
        (Some(n), None) => n.1.clone(),
        (None, _) => String::new(),
    };
    let mut p = Place::new(
        "",
        &weather::json::take(&name, place::MAX_NAME),
        &weather::json::take(&area, place::MAX_AREA),
        lat,
        lon,
    );
    p.geohash = geohash;
    p
}

/// What some text holds (typed, pasted, or shared in).
#[derive(Debug, Clone, PartialEq)]
pub enum Text {
    /// A spot, and a name from the link if it had one.
    Spot(f64, f64, Option<String>),
    /// A short link that hides its spot: whose it is, and the link.
    Short(String, String),
    /// Nothing that's a place.
    Nothing,
}

/// Reads text for a place.
pub fn read_text(text: &str) -> Text {
    if let Some((lat, lon)) = maplinks::parse(text) {
        return Text::Spot(lat, lon, maplinks::label(text));
    }
    match (maplinks::needs_lookup(text), maplinks::first_link(text)) {
        (Some(owner), Some(link)) => Text::Short(owner.to_string(), link),
        _ => Text::Nothing,
    }
}

/// Adds a place and shows it. "Added Cairns", or the place already there (within 2 km).
pub fn add(k: &mut Kept, p: Place, now: i64) -> (String, String) {
    match place::add(&mut k.places, p, &mut || new_id(now)) {
        Added::New(p) => {
            k.show_id(&p.id);
            if !p.mine {
                k.places_changed(now);
            }
            k.save();
            (p.id.clone(), fill("w_added", &[&p.name]))
        }
        Added::Already(p) => {
            k.show_id(&p.id);
            k.save_app();
            (p.id.clone(), p.name)
        }
    }
}

/// Removes a place (to the bin, unless it's My location). Returns the bin's id when it went there.
pub fn remove(k: &mut Kept, id: &str, now: i64) -> Option<String> {
    let showing = k.place().map(|p| p.id.clone());
    let p = k.places.iter().find(|p| p.id == id)?.clone();
    place::remove(&mut k.places, id);
    k.forget_raw(id);
    k.radar.set_pick(id, None);
    let bin = k.to_bin(&p, now);
    if !p.mine {
        k.places_changed(now);
    }
    match showing.filter(|s| s != id) {
        Some(s) => {
            k.show_id(&s);
        }
        None => k.show(0),
    }
    k.save();
    bin
}

/// Moves a place up (-1) or down (+1). My location stays first.
pub fn shift(k: &mut Kept, id: &str, by: i64, now: i64) {
    let Some(from) = k.places.iter().position(|p| p.id == id) else {
        return;
    };
    let to = if by < 0 {
        from.saturating_sub(1)
    } else {
        (from + 1).min(k.places.len().saturating_sub(1))
    };
    let mine_first = k.places.first().is_some_and(|p| p.mine);
    if from == to || (mine_first && (from == 0 || to == 0)) {
        return;
    }
    let showing = k.place().map(|p| p.id.clone());
    place::move_place(&mut k.places, from, to);
    if let Some(s) = showing {
        k.show_id(&s);
    }
    k.places_changed(now);
    k.save();
}

/// My location from where the phone is: added (or moved, when it's more than 2 km away) and named. Gives the place
/// and whether it changed.
pub fn mine_at(
    phone: &dyn Phone,
    k_mine: Option<&Place>,
    lat: f64,
    lon: f64,
    osm: bool,
) -> Option<Place> {
    if let Some(m) = k_mine {
        if !place::mine_moved(m, lat, lon) {
            return None;
        }
    }
    let mut p = name_point(phone, lat, lon, None, osm);
    p.mine = true;
    p.id = place::MINE.into();
    Some(p)
}

/// Puts My location in place (first), keeping which place is showing.
pub fn set_mine(k: &mut Kept, p: Place, show_it: bool) {
    let showing = k.place().map(|x| x.id.clone());
    let moved = k.places.iter().any(|x| x.mine);
    if moved {
        k.forget_raw(place::MINE);
    }
    let _ = place::add(&mut k.places, p, &mut || String::new());
    if show_it {
        k.show(0);
    } else if let Some(s) = showing {
        k.show_id(&s);
    }
    k.save();
}

/// The words for a place's line in a list: its area, or "My location · follows the phone".
pub fn line(p: &Place) -> String {
    if p.mine {
        w("w_my_location_detail")
    } else {
        p.area.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fake::{vector, Fake};

    #[test]
    fn search_asks_both_and_shows_each_place_once() {
        let f = Fake::new();
        f.answer(
            "https://api.weather.bom.gov.au/v1/locations?search=",
            &vector("bom-search-aitkenvale.json"),
        );
        f.answer(
            "https://geocoding-api.open-meteo.com/",
            &vector("om-search-townsville.json"),
        );
        let found = search(&f, "Aitkenvale").unwrap();
        assert!(!found.is_empty());
        assert!(found[0].geohash.is_some(), "BOM's first");
        assert!(found[0].area.starts_with("QLD"));
        assert!(search(&f, "B").unwrap().is_empty());
        let nothing = Fake::new();
        assert!(search(&nothing, "Aitkenvale").is_err());
    }

    #[test]
    fn points_are_named_and_places_kept_in_order() {
        let f = Fake::new();
        f.answer(
            "https://api.weather.bom.gov.au/v1/locations?search=",
            &vector("bom-search-aitkenvale.json"),
        );
        let p = name_point(&f, -19.26, 146.82, None, true);
        assert!(p.geohash.is_some());
        let far = name_point(&f, 51.5, -0.12, Some("Home"), false);
        assert_eq!(far.name, "Home");
        let none = name_point(&f, 51.5, -0.12, None, true);
        assert_eq!(none.name, "51.50° N, 0.12° W", "Nominatim didn't answer");
        f.answer(
            "https://nominatim.openstreetmap.org/reverse?",
            &vector("osm-reverse-london.json"),
        );
        let off = name_point(&f, 51.5, -0.12, None, false);
        assert_eq!(off.name, "51.50° N, 0.12° W", "OpenStreetMap is off");
        let asked = f.asked.borrow().len();
        let london = name_point(&f, 51.5, -0.12, None, true);
        assert_eq!(
            (london.name.as_str(), london.area.as_str()),
            ("Greater London", "England, United Kingdom")
        );
        assert!(london.geohash.is_none());
        assert_eq!(f.asked.borrow().len(), asked + 1);
        let home = name_point(&f, 51.5, -0.12, Some("Home"), true);
        assert_eq!(
            (home.name.as_str(), home.area.as_str()),
            ("Home", "Greater London")
        );
        let mut k = Kept::default();
        let (id, said) = add(&mut k, p.clone(), 5);
        assert!(said.starts_with("Added "));
        let (again, _) = add(&mut k, p, 6);
        assert_eq!(id, again, "the same spot once");
        add(&mut k, far, 7);
        assert_eq!(k.showing(), 1);
        shift(&mut k, &id, 1, 8);
        assert_eq!(k.places[1].id, id);
        assert_eq!(k.place().map(|p| p.name.as_str()), Some("Home"));
        // My location goes first and stays there
        let mut m = Place::new("", "My location", "", -27.47, 153.02);
        m.mine = true;
        set_mine(&mut k, m, false);
        assert!(k.places[0].mine);
        assert_eq!(k.place().map(|p| p.name.as_str()), Some("Home"));
        assert!(mine_at(&f, k.places.first(), -27.4701, 153.0201, false).is_none());
        let bin = remove(&mut k, &id, 9);
        assert!(bin.is_some());
        assert!(
            remove(&mut k, place::MINE, 10).is_none(),
            "My location isn't put in the bin"
        );
    }

    #[test]
    fn text_from_other_apps() {
        assert_eq!(
            read_text("geo:0,0?q=-19.26,146.82(Home)"),
            Text::Spot(-19.26, 146.82, Some("Home".into()))
        );
        assert!(matches!(
            read_text("Look https://maps.app.goo.gl/abc"),
            Text::Short(o, _) if o == "Google"
        ));
        assert_eq!(read_text("hello"), Text::Nothing);
    }
}
