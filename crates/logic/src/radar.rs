//! The Radar tab's pictures (0.20.4's `RadarFeed.load`): which radar a place uses (the one picked for it, else the
//! nearest within 600 km), its views, and the last hour's pictures over BOM's FTP, newest first so the latest
//! shows while the rest arrive. Pictures are kept 3 hours and BOM's layers 30 days in the app's cache, so coming back
//! is quick and nothing is fetched again unless stale.

use std::path::{Path, PathBuf};

use weather::place::Place;
use weather::radar::{self as rules, Frame, Radar};
use weather::settings::{Settings, OFF};

use crate::keep::write_whole;
use crate::phone::Phone;
use crate::picture::{self, Picture};
use crate::{fill, w};

/// Why there's no radar for a place.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoRadar {
    /// Turned off in Settings › Weather sources.
    Off,
    /// The place is outside Australia.
    Outside,
    /// No radar covers it.
    NoneNear,
}

impl NoRadar {
    /// The card's title and words.
    pub fn words(self) -> (String, String) {
        match self {
            NoRadar::Off => (w("w_radar_off_title"), w("w_radar_off")),
            NoRadar::Outside => (w("w_radar_off_title"), w("w_radar_outside")),
            NoRadar::NoneNear => (w("w_radar_off_title"), w("w_radar_none_near")),
        }
    }
}

/// The radar for a place, or why there's none.
pub fn for_place(s: &Settings, picked: Option<&str>, p: &Place) -> Result<&'static Radar, NoRadar> {
    if s.text("src_radar") == OFF {
        return Err(NoRadar::Off);
    }
    if !p.in_australia() {
        return Err(NoRadar::Outside);
    }
    rules::for_place(p.lat, p.lon, picked).ok_or(NoRadar::NoneNear)
}

/// The range to show: the one chosen, when this radar has it; else the nearest it has.
pub fn range_for(r: &Radar, chosen: i64) -> i64 {
    if r.view(chosen).is_some() {
        return chosen;
    }
    r.views
        .iter()
        .min_by_key(|v| (v.km - chosen).abs())
        .map_or(chosen, |v| v.km)
}

/// The view's pictures and layers, as kept files.
#[derive(Debug, Clone, Default)]
pub struct Loaded {
    /// The pictures, oldest first, each with its kept file.
    pub frames: Vec<(Frame, PathBuf)>,
    /// BOM's layers under the rain that are kept.
    pub under: Vec<PathBuf>,
    /// BOM's layers over the rain that are kept.
    pub over: Vec<PathBuf>,
}

fn dir(cache: &Path, sub: &str) -> PathBuf {
    let d = cache.join("radar").join(sub);
    let _ = std::fs::create_dir_all(&d);
    d
}

fn age_ms(path: &Path, now: i64) -> Option<i64> {
    let m = std::fs::metadata(path).ok()?.modified().ok()?;
    let at = m
        .duration_since(std::time::UNIX_EPOCH)
        .ok()
        .map(|d| i64::try_from(d.as_millis()).unwrap_or(i64::MAX))?;
    Some(now - at)
}

fn tidy(dir: &Path, now: i64, layer: bool) {
    if let Ok(rd) = std::fs::read_dir(dir) {
        for e in rd.flatten() {
            let p = e.path();
            if let Some(age) = age_ms(&p, now) {
                if rules::stale(now - age, now, layer) {
                    let _ = std::fs::remove_file(&p);
                }
            }
        }
    }
}

fn kept(path: &Path) -> bool {
    std::fs::metadata(path).is_ok_and(|m| m.len() > 0)
}

/// Fetches a view's pictures from the last hour and BOM's layers for it (away from the screen's thread).
/// `progress` hears (done, total), and each picture as soon as it's kept (newest first).
pub fn load(
    phone: &dyn Phone,
    radar: &Radar,
    km: i64,
    progress: &dyn Fn(usize, usize),
) -> Result<Loaded, String> {
    let view = radar.view(km).ok_or_else(|| w("w_radar_none_near"))?;
    let product = radar.product(view.res);
    let cache = phone
        .cache()
        .or_else(|| phone.files())
        .ok_or_else(|| fill("w_radar_failed", &[&w("w_why_unknown")]))?;
    let now = phone.now();
    let (fdir, ldir) = (dir(&cache, "frames"), dir(&cache, "layers"));
    tidy(&fdir, now, false);
    tidy(&ldir, now, true);
    let fail = |e: String| fill("w_radar_failed", &[e.trim_end_matches('.')]);
    let mut ftp = phone.ftp().map_err(fail)?;
    ftp.cwd(weather::ftp::RADAR_DIR).map_err(fail)?;
    let names = ftp.list(&rules::listing_pattern(&product)).map_err(fail)?;
    let frames = rules::frames(&names, &product, now);
    if frames.is_empty() {
        return Ok(Loaded::default());
    }
    let (under, over) = rules::layer_names(&product);
    let missing: Vec<String> = under
        .iter()
        .chain(over.iter())
        .filter(|n| !kept(&ldir.join(n)))
        .cloned()
        .collect();
    let new_frames: Vec<&Frame> = frames
        .iter()
        .filter(|f| !kept(&fdir.join(&f.name)))
        .collect();
    let total = new_frames.len() + missing.len();
    let mut done = 0;
    progress(done, total);
    for f in new_frames.iter().rev() {
        if let Ok(bytes) = ftp.get(&f.name) {
            if rules::is_png(&bytes) {
                write_whole(&fdir.join(&f.name), &bytes);
            }
        }
        done += 1;
        progress(done, total);
    }
    if !missing.is_empty() {
        ftp.cwd(weather::ftp::LAYERS_DIR).map_err(fail)?;
        for n in &missing {
            // a layer BOM doesn't have for this view (some have no topography) is left out
            if let Ok(bytes) = ftp.get(n) {
                if rules::is_png(&bytes) {
                    write_whole(&ldir.join(n), &bytes);
                }
            }
            done += 1;
            progress(done, total);
        }
    }
    let keep_layers = |l: &[String]| -> Vec<PathBuf> {
        l.iter().map(|n| ldir.join(n)).filter(|p| kept(p)).collect()
    };
    Ok(Loaded {
        frames: frames
            .iter()
            .map(|f| (f.clone(), fdir.join(&f.name)))
            .filter(|(_, p)| kept(p))
            .collect(),
        under: keep_layers(&under),
        over: keep_layers(&over),
    })
}

/// The pictures kept already for a view (shown straight away while new ones are asked for).
pub fn kept_view(phone: &dyn Phone, radar: &Radar, km: i64) -> Loaded {
    let (Some(view), Some(cache)) = (radar.view(km), phone.cache().or_else(|| phone.files()))
    else {
        return Loaded::default();
    };
    let product = radar.product(view.res);
    let (fdir, ldir) = (dir(&cache, "frames"), dir(&cache, "layers"));
    let names: Vec<String> = std::fs::read_dir(&fdir)
        .map(|rd| {
            rd.flatten()
                .filter_map(|e| e.file_name().to_str().map(str::to_string))
                .collect()
        })
        .unwrap_or_default();
    let frames = rules::frames(&names, &product, phone.now());
    let (under, over) = rules::layer_names(&product);
    let keep = |l: &[String]| -> Vec<PathBuf> {
        l.iter().map(|n| ldir.join(n)).filter(|p| kept(p)).collect()
    };
    Loaded {
        frames: frames
            .iter()
            .filter(|f| {
                rules::time_of(&f.name).is_some_and(|t| t >= phone.now() - rules::FRAMES_KEEP_MS)
            })
            .map(|f| (f.clone(), fdir.join(&f.name)))
            .collect(),
        under: keep(&under),
        over: keep(&over),
    }
}

/// Reads kept files and draws them together (None when none can be read).
pub fn layers(paths: &[PathBuf]) -> Option<Picture> {
    let pics: Vec<Picture> = paths
        .iter()
        .filter_map(|p| std::fs::read(p).ok())
        .filter_map(|b| picture::decode(&b))
        .collect();
    picture::stack(&pics)
}

/// One kept picture.
pub fn frame(path: &Path) -> Option<Picture> {
    picture::decode(&std::fs::read(path).ok()?)
}

/// Where the place is on the view's picture (fractions across and down).
pub fn marker(radar: &Radar, km: i64, p: &Place) -> Option<(f64, f64)> {
    rules::position(radar, radar.view(km)?, p.lat, p.lon)
}

/// "Which radar?": the radars nearest the place, closest first, "Always the nearest" first: (radar id or "",
/// title, line).
pub fn choices(p: &Place, showing: Option<&str>) -> Vec<(String, String, String)> {
    let mut out = vec![(String::new(), w("w_radar_nearest"), String::new())];
    for (r, km) in rules::nearest(p.lat, p.lon, rules::PICKER_COUNT) {
        let (t, l) = rules::picker_row(r, km, showing == Some(r.id.as_str()));
        out.push((r.id.clone(), t, l));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fake::{vector_bytes, Fake};

    #[test]
    fn pictures_newest_first_then_kept() {
        let cache = tempfile::tempdir().unwrap();
        let mut f = Fake::new();
        f.cache = Some(cache.path().to_path_buf());
        // the picture's own time: 14 Dec 2026 08:14 UTC; the phone an hour later
        f.now
            .set(weather::radar::time_of("IDR1063.T.202612140814.png").unwrap() + 30 * 60_000);
        let png = vector_bytes("IDR1063.T.202612140814.png");
        {
            let mut files = f.ftp_files.borrow_mut();
            for n in ["IDR1063.T.202612140814.png", "IDR1063.T.202612140820.png"] {
                files.insert(format!("/anon/gen/radar/{n}"), png.clone());
            }
            files.insert(
                "/anon/gen/radar_transparencies/IDR1063.background.png".into(),
                png.clone(),
            );
        }
        let r = weather::radar::by_id("106").unwrap();
        let seen = std::cell::RefCell::new(Vec::new());
        let l = load(&f, r, 128, &|d, t| seen.borrow_mut().push((d, t))).unwrap();
        assert_eq!(l.frames.len(), 2);
        assert_eq!(l.under.len(), 1, "a missing layer is left out");
        assert_eq!(seen.borrow().last(), Some(&(6, 6)));
        assert!(layers(&l.under).is_some());
        // a second time, nothing is fetched again
        let again = std::cell::RefCell::new(Vec::new());
        load(&f, r, 128, &|d, t| again.borrow_mut().push((d, t))).unwrap();
        assert_eq!(
            again.borrow().last(),
            Some(&(3, 3)),
            "only the layers BOM didn't have"
        );
        assert_eq!(kept_view(&f, r, 128).frames.len(), 2);
    }

    #[test]
    fn which_radar() {
        let s = Settings::new();
        let aitkenvale = Place::new("b", "Aitkenvale", "QLD", -19.26, 146.82);
        let r = for_place(&s, None, &aitkenvale).unwrap();
        assert_eq!(r.name, "Townsville");
        assert!(marker(r, 128, &aitkenvale).is_some());
        let london = Place::new("l", "London", "", 51.5, -0.12);
        assert_eq!(for_place(&s, None, &london), Err(NoRadar::Outside));
        let mut off = Settings::new();
        off.set("src_radar", &serde_json::json!("off")).unwrap();
        assert_eq!(for_place(&off, None, &aitkenvale), Err(NoRadar::Off));
        assert_eq!(choices(&aitkenvale, Some("106")).len(), 7);
        assert_eq!(range_for(r, 128), 128);
    }
}
