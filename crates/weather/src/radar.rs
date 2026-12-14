//! BOM's own radar pictures (0.20.4's `RadarFeed`): each radar's 64, 128, 256 and 512 km views, a new picture every
//! 5 to 10 minutes, drawn on BOM's background, topography, towns and range rings. Which radars there are, where,
//! and each picture's exact corners come from BOM's coordinate files, kept with the app as `data/bom_radars.tsv`
//! (facts, unchanged). Pictures are gnomonic and centred on the radar; a point's place on a picture comes from the
//! corners. The pictures themselves come over BOM's anonymous FTP ([`crate::ftp`]).

use std::sync::OnceLock;

use crate::geo;
use crate::words::fill;

/// BOM's radar list (id, view, name, centre, four corners), from radar_transparencies/coordinates.
pub const RADARS_TSV: &str = include_str!("../data/bom_radars.tsv");
/// A radar further than this (km) doesn't cover a place.
pub const COVER_KM: f64 = 600.0;
/// Pictures are kept this long (ms).
pub const FRAMES_KEEP_MS: i64 = 3 * 3_600_000;
/// Layers are kept this long (ms).
pub const LAYERS_KEEP_MS: i64 = 30 * 24 * 3_600_000;
/// How far back the loop goes (minutes).
pub const LOOP_MINUTES: i64 = 60;
/// The most pictures in the loop.
pub const LOOP_MAX: usize = 12;
/// The radars offered in "Which radar?".
pub const PICKER_COUNT: usize = 6;
/// BOM's layers under the rain, in drawing order.
pub const UNDER: [&str; 2] = ["background", "topography"];
/// BOM's layers over the rain.
pub const OVER: [&str; 2] = ["locations", "range"];

/// BOM's view number for a range: 1 = 512 km … 4 = 64 km.
pub fn km_of(res: u8) -> Option<i64> {
    match res {
        1 => Some(512),
        2 => Some(256),
        3 => Some(128),
        4 => Some(64),
        _ => None,
    }
}

/// One of a radar's views.
#[derive(Debug, Clone, PartialEq)]
pub struct View {
    /// BOM's product number (1 to 4).
    pub res: u8,
    /// Its range in km.
    pub km: i64,
    /// Its corners (lat, lon): 0 bottom-left, 1 top-left, 2 top-right, 3 bottom-right.
    pub corners: [(f64, f64); 4],
}

/// A radar.
#[derive(Debug, Clone, PartialEq)]
pub struct Radar {
    /// BOM's id ("106").
    pub id: String,
    /// "Townsville"
    pub name: String,
    /// Where it is.
    pub lat: f64,
    /// Where it is.
    pub lon: f64,
    /// Its views, smallest range first.
    pub views: Vec<View>,
}

impl Radar {
    /// BOM's product for a view: "IDR1063".
    pub fn product(&self, res: u8) -> String {
        format!("IDR{}{res}", self.id)
    }

    /// The view with that range.
    pub fn view(&self, km: i64) -> Option<&View> {
        self.views.iter().find(|v| v.km == km)
    }

    /// The header card's line: "Townsville · 128 km".
    pub fn line(&self, km: i64) -> String {
        format!("{} · {km} km", self.name)
    }
}

/// Reads the radar list: id, view, name, centre lat, centre lon, then the four corners (lat, lon). Comments (#),
/// short or broken lines are left out.
pub fn parse(tsv: &str) -> Vec<Radar> {
    let mut out: Vec<Radar> = Vec::new();
    for line in tsv.lines() {
        if line.trim().is_empty() || line.starts_with('#') {
            continue;
        }
        let f: Vec<&str> = line.split('\t').collect();
        if f.len() < 13 {
            continue;
        }
        let (Some(id), Some(res), Some(name)) = (f.first(), f.get(1), f.get(2)) else {
            continue;
        };
        let Ok(res) = res.trim().parse::<u8>() else {
            continue;
        };
        let Some(km) = km_of(res) else { continue };
        let nums: Option<Vec<f64>> = f
            .iter()
            .skip(3)
            .take(10)
            .map(|x| x.trim().parse::<f64>().ok())
            .collect();
        let Some(n) = nums else { continue };
        let g = |i: usize| n.get(i).copied().unwrap_or(0.0);
        let view = View {
            res,
            km,
            corners: [(g(2), g(3)), (g(4), g(5)), (g(6), g(7)), (g(8), g(9))],
        };
        match out.iter_mut().find(|r| r.id == *id) {
            Some(r) => r.views.push(view),
            None => out.push(Radar {
                id: id.to_string(),
                name: name.to_string(),
                lat: g(0),
                lon: g(1),
                views: vec![view],
            }),
        }
    }
    for r in &mut out {
        r.views.sort_by_key(|v| v.km);
    }
    out
}

/// Every radar BOM has pictures from.
pub fn all() -> &'static [Radar] {
    static R: OnceLock<Vec<Radar>> = OnceLock::new();
    R.get_or_init(|| parse(RADARS_TSV))
}

/// A radar by its id.
pub fn by_id(id: &str) -> Option<&'static Radar> {
    all().iter().find(|r| r.id == id)
}

/// The radars nearest a point, closest first, with their distance (km).
pub fn nearest(lat: f64, lon: f64, count: usize) -> Vec<(&'static Radar, f64)> {
    let mut v: Vec<(&Radar, f64)> = all()
        .iter()
        .map(|r| (r, geo::km(lat, lon, r.lat, r.lon)))
        .collect();
    v.sort_by(|a, b| a.1.total_cmp(&b.1));
    v.truncate(count);
    v
}

/// The radar for a place: the one picked for it, else the nearest that covers it (600 km at most).
pub fn for_place(lat: f64, lon: f64, picked: Option<&str>) -> Option<&'static Radar> {
    if let Some(r) = picked.and_then(by_id) {
        return Some(r);
    }
    nearest(lat, lon, 1)
        .into_iter()
        .next()
        .filter(|(_, d)| *d < COVER_KM)
        .map(|(r, _)| r)
}

/// "Which radar?"'s row: (name with " (showing)", "37 km away · 64, 128, 256, 512 km views").
pub fn picker_row(r: &Radar, km_away: f64, showing: bool) -> (String, String) {
    let views: Vec<String> = r.views.iter().map(|v| v.km.to_string()).collect();
    (
        if showing {
            fill("w_radar_showing", &[&r.name])
        } else {
            r.name.clone()
        },
        fill(
            "w_radar_away",
            &[&crate::json::round(km_away).to_string(), &views.join(", ")],
        ),
    )
}

/// A picture: BOM's file name and when it was taken (ms, UTC).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Frame {
    /// "IDR1063.T.202612051340.png"
    pub name: String,
    /// When.
    pub at: i64,
}

/// When a picture was taken, from its name (`….T.yyyyMMddHHmm.png`, UTC).
pub fn time_of(name: &str) -> Option<i64> {
    let stamp = name.strip_suffix(".png")?;
    let p = stamp.rfind(".T.")?;
    let s = stamp.get(p + 3..)?;
    if s.len() != 12 || !s.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let n = |a: usize, b: usize| s.get(a..b).and_then(|x| x.parse::<i32>().ok());
    let date = jiff::civil::Date::new(
        i16::try_from(n(0, 4)?).ok()?,
        i8::try_from(n(4, 6)?).ok()?,
        i8::try_from(n(6, 8)?).ok()?,
    )
    .ok()?;
    let dt = date.to_datetime(
        jiff::civil::Time::new(
            i8::try_from(n(8, 10)?).ok()?,
            i8::try_from(n(10, 12)?).ok()?,
            0,
            0,
        )
        .ok()?,
    );
    dt.to_zoned(jiff::tz::TimeZone::UTC)
        .ok()
        .map(|z| z.timestamp().as_millisecond())
}

/// The loop's pictures from a folder listing: this product's, from the last hour, oldest first, at most 12; when
/// there's none in the last hour, the newest there is, so the screen isn't empty.
pub fn frames(names: &[String], product: &str, now: i64) -> Vec<Frame> {
    let prefix = format!("{product}.T.");
    let mut all: Vec<Frame> = names
        .iter()
        .filter(|n| n.starts_with(&prefix))
        .filter_map(|n| {
            time_of(n).map(|at| Frame {
                name: n.clone(),
                at,
            })
        })
        .collect();
    all.sort_by_key(|f| f.at);
    let recent: Vec<Frame> = all
        .iter()
        .filter(|f| f.at >= now - LOOP_MINUTES * 60_000)
        .cloned()
        .collect();
    let mut chosen = if recent.is_empty() {
        all.last().cloned().into_iter().collect()
    } else {
        recent
    };
    if chosen.len() > LOOP_MAX {
        chosen.drain(..chosen.len() - LOOP_MAX);
    }
    chosen
}

/// The pattern the listing asks for: "IDR1063.T.*".
pub fn listing_pattern(product: &str) -> String {
    format!("{product}.T.*")
}

/// A view's layer files, in drawing order: under the rain, then over it ("IDR1063.background.png"…).
pub fn layer_names(product: &str) -> (Vec<String>, Vec<String>) {
    let f = |l: &[&str]| l.iter().map(|x| format!("{product}.{x}.png")).collect();
    (f(&UNDER), f(&OVER))
}

/// The order to fetch a view's files: the pictures newest first (so the latest shows while the rest arrive), then
/// the layers not already kept.
pub fn fetch_order(frames: &[Frame], layers_missing: &[String]) -> Vec<String> {
    frames
        .iter()
        .rev()
        .map(|f| f.name.clone())
        .chain(layers_missing.iter().cloned())
        .collect()
}

/// Only real pictures are kept: a PNG's signature.
pub fn is_png(bytes: &[u8]) -> bool {
    bytes.len() >= 8 && bytes.get(1..4) == Some(b"PNG")
}

/// Whether a kept file is too old to use (pictures 3 hours, layers 30 days).
pub fn stale(saved_at: i64, now: i64, layer: bool) -> bool {
    saved_at
        < now
            - if layer {
                LAYERS_KEEP_MS
            } else {
                FRAMES_KEEP_MS
            }
}

/// "Getting the radar pictures: 3 of 15".
pub fn loading_words(done: usize, total: usize) -> String {
    fill(
        "w_radar_loading_n",
        &[&done.to_string(), &total.to_string()],
    )
}

/// The gnomonic projection of a point, centred on (lat0, lon0); `None` on the far side of the earth.
pub fn gnomonic(lat0: f64, lon0: f64, lat: f64, lon: f64) -> Option<(f64, f64)> {
    let (p0, l0, p, l) = (
        lat0.to_radians(),
        lon0.to_radians(),
        lat.to_radians(),
        lon.to_radians(),
    );
    let cos_c = p0.sin() * p.sin() + p0.cos() * p.cos() * (l - l0).cos();
    if cos_c <= 0.0 {
        return None;
    }
    let x = p.cos() * (l - l0).sin() / cos_c;
    let y = (p0.cos() * p.sin() - p0.sin() * p.cos() * (l - l0).cos()) / cos_c;
    Some((x, y))
}

/// Where a point falls on a view's picture, as fractions across (0 left, 1 right) and down (0 top, 1 bottom), or
/// `None` when it's off the picture.
pub fn position(radar: &Radar, view: &View, lat: f64, lon: f64) -> Option<(f64, f64)> {
    let p = gnomonic(radar.lat, radar.lon, lat, lon)?;
    let mut cs = [(0.0, 0.0); 4];
    for (i, (la, lo)) in view.corners.iter().enumerate() {
        if let Some(c) = cs.get_mut(i) {
            *c = gnomonic(radar.lat, radar.lon, *la, *lo)?;
        }
    }
    let [c0, c1, c2, c3] = cs;
    let left = (c0.0 + c1.0) / 2.0;
    let right = (c2.0 + c3.0) / 2.0;
    let top = (c1.1 + c2.1) / 2.0;
    let bottom = (c0.1 + c3.1) / 2.0;
    let x = (p.0 - left) / (right - left);
    let y = (top - p.1) / (top - bottom);
    if (0.0..=1.0).contains(&x) && (0.0..=1.0).contains(&y) {
        Some((x, y))
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn radars_from_bom() {
        assert!(all().len() > 50);
        let tsv = by_id("106").unwrap();
        assert_eq!(tsv.name, "Townsville");
        assert_eq!(
            tsv.views.iter().map(|v| v.km).collect::<Vec<_>>(),
            vec![64, 128, 256, 512]
        );
        assert_eq!(tsv.product(3), "IDR1063");
        assert!(by_id("73").is_none());
        assert_eq!(by_id("19").unwrap().product(3), "IDR193");
        assert_eq!(tsv.line(128), "Townsville · 128 km");
        assert!(parse("# c\n01\t9\tX\t1\t1\t1\t1\t1\t1\t1\t1\t1\t1\nshort\n02\t1\tY\tz\t1\t1\t1\t1\t1\t1\t1\t1\t1").is_empty());
    }

    #[test]
    fn the_radar_for_a_place() {
        let near = nearest(-19.31, 146.69, 3);
        assert_eq!(near[0].0.id, "106");
        assert!(near[0].1 < near[1].1);
        assert_eq!(for_place(-19.31, 146.69, None).unwrap().id, "106");
        assert_eq!(for_place(-19.31, 146.69, Some("19")).unwrap().id, "19");
        assert_eq!(for_place(-19.31, 146.69, Some("nope")).unwrap().id, "106");
        assert!(for_place(51.5, -0.12, None).is_none());
        let (a, b) = picker_row(by_id("106").unwrap(), 14.4, true);
        assert_eq!(a, "Townsville (showing)");
        assert_eq!(b, "14 km away · 64, 128, 256, 512 km views");
    }

    #[test]
    fn frames_from_a_listing() {
        let ms = |s: &str| time_of(&format!("IDR1063.T.{s}.png")).unwrap();
        let now = ms("202612051352");
        let start = ms("202612051154");
        let mut names: Vec<String> = (0..24)
            .map(|i| {
                let t = jiff::Timestamp::from_millisecond(start + i * 5 * 60_000).unwrap();
                format!("IDR1063.T.{}.png", t.strftime("%Y%m%d%H%M"))
            })
            .collect();
        names.extend(["IDR1064.T.202612051349.png", "IDR1063.gif", "junk"].map(String::from));
        let f = frames(&names, "IDR1063", now);
        assert_eq!(f.len(), 12);
        assert_eq!(f.last().unwrap().name, "IDR1063.T.202612051349.png");
        assert!(f.windows(2).all(|p| p[0].at < p[1].at));
        assert_eq!(frames(&names, "IDR1063", now + 24 * 3_600_000).len(), 1);
        assert!(frames(&names, "IDR999", now).is_empty());
        let order = fetch_order(&f, &["IDR1063.range.png".to_string()]);
        assert_eq!(order[0], "IDR1063.T.202612051349.png");
        assert_eq!(order.last().unwrap(), "IDR1063.range.png");
    }

    #[test]
    fn picture_times_and_files() {
        assert_eq!(
            time_of("IDR1063.T.202612051349.png"),
            crate::time::instant("2026-12-05T13:49:00Z")
        );
        assert_eq!(time_of("IDR1063.background.png"), None);
        assert_eq!(time_of("IDR1063.T.202613051349.png"), None);
        assert_eq!(listing_pattern("IDR1063"), "IDR1063.T.*");
        let (under, over) = layer_names("IDR1063");
        assert_eq!(
            under,
            vec!["IDR1063.background.png", "IDR1063.topography.png"]
        );
        assert_eq!(over, vec!["IDR1063.locations.png", "IDR1063.range.png"]);
        assert!(is_png(b"\x89PNG\r\n\x1a\n...."));
        assert!(!is_png(b"<html>"));
        assert!(stale(0, FRAMES_KEEP_MS + 1, false));
        assert!(!stale(0, FRAMES_KEEP_MS + 1, true));
        assert_eq!(loading_words(3, 15), "Getting the radar pictures: 3 of 15");
        assert_eq!(km_of(9), None);
    }

    #[test]
    fn where_a_place_is_on_the_picture() {
        let tsv = by_id("106").unwrap();
        let v = tsv.view(128).unwrap();
        let mid = position(tsv, v, tsv.lat, tsv.lon).unwrap();
        assert!((mid.0 - 0.5).abs() < 0.01 && (mid.1 - 0.5).abs() < 0.01);
        let home = position(tsv, v, -19.31, 146.69).unwrap();
        assert!(home.0 > 0.5 && home.0 < 0.6);
        assert!(home.1 < 0.5 && home.1 > 0.4);
        assert!(position(tsv, v, -27.47, 153.02).is_none());
        let tl = position(tsv, v, v.corners[1].0, v.corners[1].1).unwrap();
        assert!(tl.0.abs() < 0.01 && tl.1.abs() < 0.01);
        assert!(gnomonic(0.0, 0.0, 0.0, 180.0).is_none());
    }
}
