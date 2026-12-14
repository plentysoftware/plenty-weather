//! One place's weather (0.20.4's `WeatherRepo.fetch`): BOM's place for the point looked up once and kept with the
//! place, then every source the place needs asked side by side, a failed one keeping its last answer, and the
//! answers kept as `weather/<id>.json`. Weather fresher than 10 minutes isn't fetched again unless pulled. The kept
//! state is locked only before and after the network, never during it, so the screen never waits on the network.

use std::sync::{Mutex, MutexGuard};

use weather::forecast::{self, Raw, Round};
use weather::model::Weather;
use weather::place::{self, Place};
use weather::settings::Settings;

use crate::keep::Kept;
use crate::phone::Phone;

fn lock(k: &Mutex<Kept>) -> MutexGuard<'_, Kept> {
    k.lock().unwrap_or_else(|e| e.into_inner())
}

/// What a fetch needs, taken from what's kept.
#[derive(Debug, Clone)]
pub struct Job {
    /// The place.
    pub place: Place,
    /// Weather's settings.
    pub settings: Settings,
    /// The place's kept answers.
    pub old: Option<Raw>,
}

/// What came back.
#[derive(Debug, Clone)]
pub struct Done {
    /// The place, with anything learned (BOM's geohash, its time zone).
    pub place: Place,
    /// The answers put together with what was kept.
    pub raw: Raw,
    /// Whether to keep them (not when nothing came and nothing was kept).
    pub save: bool,
}

/// The weather kept for a place, put together (None when there's nothing yet).
pub fn kept_weather(k: &Kept, place: &Place, now: i64) -> Option<Weather> {
    let raw = k.raw(&place.id)?;
    let w = forecast::combine(place, &raw, &k.settings, now);
    (!w.is_empty()).then_some(w)
}

/// Whether a place's weather is fetched now: pulled, or nothing fresh is kept.
pub fn wanted(k: &Kept, id: &str, now: i64, pulled: bool) -> bool {
    pulled || !k.raw(id).is_some_and(|r| r.is_fresh(now))
}

/// The job for a place, if it's one of the places.
pub fn job(k: &Kept, id: &str) -> Option<Job> {
    let place = k.places.iter().find(|p| p.id == id)?.clone();
    Some(Job {
        old: k.raw(id),
        settings: k.settings.clone(),
        place,
    })
}

/// Asks every source (the network; nothing locked). `answered` hears (so far, of).
pub fn run(phone: &dyn Phone, job: Job, answered: &(dyn Fn(usize, usize) + Sync)) -> Done {
    let mut place = job.place;
    if let Some(url) = forecast::lookup_url(&place, &job.settings) {
        if let Ok(answer) = phone.fetch(&url) {
            place.geohash = Some(forecast::geohash_from_lookup(&place, Some(&answer)));
        }
    }
    let asks = forecast::requests(&place, &job.settings);
    let urls: Vec<String> = asks.iter().map(|r| r.url.clone()).collect();
    let total = urls.len();
    answered(0, total);
    let got = phone.fetch_all(&urls, &|n| answered(n, total));
    let mut round = Round::default();
    for (ask, r) in asks.iter().zip(got) {
        match r {
            Ok(text) if forecast::accept_answer(&text) => round.got.push((ask.source, text)),
            _ => round.failed.push(ask.source),
        }
    }
    let (raw, save) = forecast::merge(
        job.old.as_ref(),
        &round,
        &place,
        &job.settings,
        phone.now(),
    );
    if let Some(zone) = forecast::learned_zone(&place, &raw) {
        place.timezone = Some(zone);
    }
    Done { place, raw, save }
}

/// Keeps what came (the place's geohash and zone too) and gives the weather put together.
pub fn apply(k: &mut Kept, done: &Done, now: i64) -> Weather {
    let old = k.places.iter().find(|p| p.id == done.place.id).cloned();
    if let Some(old) = old {
        if old.geohash != done.place.geohash || old.timezone != done.place.timezone {
            let mut p = old.clone();
            p.geohash = done.place.geohash.clone();
            p.timezone = done.place.timezone.clone();
            place::update(&mut k.places, &p);
            k.save_places();
        }
    }
    if done.save {
        k.keep_raw(&done.place.id, &done.raw);
    }
    let mut w = forecast::combine(&done.place, &done.raw, &k.settings, now);
    w.problems = done.raw.problems.clone();
    w
}

/// Fetches a place's weather when it's wanted (or `pulled`): the weather, or None for a place that's gone or isn't
/// due.
pub fn refresh(
    phone: &dyn Phone,
    kept: &Mutex<Kept>,
    id: &str,
    pulled: bool,
    answered: &(dyn Fn(usize, usize) + Sync),
) -> Option<Weather> {
    let job = {
        let k = lock(kept);
        if !wanted(&k, id, phone.now(), pulled) {
            return None;
        }
        job(&k, id)?
    };
    let done = run(phone, job, answered);
    let mut k = lock(kept);
    Some(apply(&mut k, &done, phone.now()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fake::{vector, Fake};

    fn aitkenvale() -> Place {
        Place::new("b1", "Aitkenvale", "QLD 4814", -19.26, 146.82)
    }

    fn phone() -> (Fake, tempfile::TempDir) {
        let d = tempfile::tempdir().unwrap();
        let mut f = Fake::new();
        f.files = Some(d.path().to_path_buf());
        f.answer(
            "https://api.weather.bom.gov.au/v1/locations?search=",
            &vector("bom-search-aitkenvale.json"),
        );
        f.answer(
            "https://api.weather.bom.gov.au/v1/locations/rk86kv/observations",
            &vector("bom-rk86kv-observations.json"),
        );
        f.answer(
            "https://api.weather.bom.gov.au/v1/locations/rk86kv/forecasts/daily",
            &vector("bom-rk86kv-forecasts-daily.json"),
        );
        f.answer(
            "https://api.weather.bom.gov.au/v1/locations/rk86kv/forecasts/hourly",
            &vector("bom-rk86kv-forecasts-hourly.json"),
        );
        f.answer(
            "https://api.weather.bom.gov.au/v1/locations/rk86kv/warnings",
            &vector("bom-rk86kv-warnings.json"),
        );
        f.answer(
            "https://api.open-meteo.com/",
            &vector("om-forecast-aitkenvale.json"),
        );
        f.answer(
            "https://air-quality-api.open-meteo.com/",
            &vector("om-air-aitkenvale.json"),
        );
        (f, d)
    }

    #[test]
    fn every_source_once_then_kept() {
        let (f, d) = phone();
        let mut k = Kept::open(Some(d.path()), f.now.get());
        k.places.push(aitkenvale());
        let kept = Mutex::new(k);
        let counts = Mutex::new(Vec::new());
        let w = refresh(&f, &kept, "b1", false, &|n, of| {
            counts.lock().unwrap().push((n, of));
        })
        .unwrap();
        assert!(!w.is_empty());
        assert!(w.problems.is_empty(), "{:?}", w.problems);
        assert_eq!(counts.lock().unwrap().last(), Some(&(6, 6)));
        let k = kept.lock().unwrap();
        assert!(k.places[0].geohash.is_some(), "BOM's place kept with it");
        assert!(k.places[0].timezone.is_some(), "the zone learned");
        assert!(kept_weather(&k, &k.places[0], f.now.get()).is_some());
        drop(k);
        // fresh: not asked again unless pulled
        let asked = f.asked.borrow().len();
        assert!(refresh(&f, &kept, "b1", false, &|_, _| {}).is_none());
        assert_eq!(f.asked.borrow().len(), asked);
    }

    #[test]
    fn a_failed_source_keeps_its_last_answer() {
        let (f, d) = phone();
        let mut k = Kept::open(Some(d.path()), f.now.get());
        k.places.push(aitkenvale());
        let kept = Mutex::new(k);
        refresh(&f, &kept, "b1", false, &|_, _| {}).unwrap();
        f.fail("https://air-quality-api.open-meteo.com/");
        f.now.set(f.now.get() + 20 * 60_000);
        let w = refresh(&f, &kept, "b1", true, &|_, _| {}).unwrap();
        assert_eq!(w.problems.len(), 1);
        assert!(w.air.is_some(), "the old air quality still shows");
    }

    #[test]
    fn nothing_came_and_nothing_kept_saves_nothing() {
        let d = tempfile::tempdir().unwrap();
        let mut f = Fake::new();
        f.files = Some(d.path().to_path_buf());
        let mut k = Kept::open(Some(d.path()), f.now.get());
        k.places.push(Place::new("l", "London", "England", 51.5, -0.12));
        let kept = Mutex::new(k);
        let w = refresh(&f, &kept, "l", false, &|_, _| {}).unwrap();
        assert!(w.is_empty());
        assert!(kept.lock().unwrap().raw("l").is_none());
    }
}
