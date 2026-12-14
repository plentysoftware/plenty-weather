//! The background check (0.20.4's `AlertWorker`), every `n_every` minutes with a network, for your places (or the
//! first): new or renewed BOM warnings told once per issue, rain about to start once per wet spell, the daily
//! forecast at its time; what's been told forgotten after 10 days; the widgets get what was just fetched. Warnings
//! get Read the warning and Open radar, rain soon gets Open radar; a tap opens the app at that tab and place.

use std::sync::{Mutex, MutexGuard};

use weather::notify::{self, Button, Notice};
use weather::time;

use crate::keep::Kept;
use crate::phone::{self, Note, Phone};
use crate::views;

/// The background check's job: 0.20.4's unique work name, so the old schedule is replaced, not doubled.
pub const JOB: &str = notify::WORK_NAME;
/// The widgets' own job (0.20.4's name).
pub const WIDGETS_JOB: &str = "weather-widgets";
/// Sync with Plenty Connect and the folder, and a backup when one is due.
pub const SYNC_JOB: &str = "weather_sync";

fn lock(k: &Mutex<Kept>) -> MutexGuard<'_, Kept> {
    k.lock().unwrap_or_else(|e| e.into_inner())
}

/// A notification's number from its key (Java's `String.hashCode`, as 0.20.4 numbered them).
pub fn note_id(key: &str) -> i32 {
    key.encode_utf16()
        .fold(0i32, |h, c| h.wrapping_mul(31).wrapping_add(i32::from(c)))
}

/// Where the app opens: `tab:place` (Alerts with a warning open: `alerts:place:warning`).
pub fn place_of(tab: &str, place: &str, warning: Option<&str>) -> String {
    match warning {
        Some(x) => format!("{tab}:{place}:{x}"),
        None => format!("{tab}:{place}"),
    }
}

/// The notification for a notice.
pub fn note(n: &Notice) -> Note {
    Note {
        id: note_id(&n.key),
        channel: n.channel.id().into(),
        title: n.title.clone(),
        text: n.text.clone(),
        open: place_of(n.tab, &n.place_id, n.warning_id.as_deref()),
        buttons: n
            .buttons
            .iter()
            .map(|b| {
                let warning = match b {
                    Button::ReadWarning => n.warning_id.as_deref(),
                    Button::OpenRadar => None,
                };
                (b.words(), place_of(b.tab(), &n.place_id, warning))
            })
            .collect(),
    }
}

/// Sets the background work: the check (or none when everything is off), and the widgets' updates.
pub fn schedule(phone: &dyn Phone, k: &Kept) {
    phone.every(JOB, notify::schedule(&k.settings).unwrap_or(0));
    let every = k.settings.int("widget_every");
    let has = !phone.widget_ids().is_empty() || !k.widgets.is_empty();
    phone.every(
        WIDGETS_JOB,
        if has && every > 0 { every.max(15) } else { 0 },
    );
}

/// One check. Returns how many notifications were shown.
pub fn check(phone: &dyn Phone, kept: &Mutex<Kept>) -> usize {
    let places = {
        let k = lock(kept);
        if notify::schedule(&k.settings).is_none() {
            return 0;
        }
        notify::places_to_check(&k.places, &k.settings).to_vec()
    };
    let mut shown = 0;
    for (i, p) in places.iter().enumerate() {
        let wx = crate::fetch::refresh(phone, kept, &p.id, false, &|_, _| {}).or_else(|| {
            let k = lock(kept);
            crate::fetch::kept_weather(&k, p, phone.now())
        });
        let Some(wx) = wx else { continue };
        let mut k = lock(kept);
        let region = views::region(&k, &phone.country(), phone.phone_24());
        let s = views::shown(&k, Some(p), &region, phone.now());
        let today = phone::local_now(phone).date();
        let settings = k.settings.clone();
        let tz = s.tz.clone();
        let notices = notify::check_place(
            p,
            i,
            &wx,
            &settings,
            &mut k.seen,
            phone.now(),
            phone::minutes_now(phone),
            today,
            &s.units,
            &|at| time::time(at, &tz, s.h24),
        );
        for n in &notices {
            phone.notify(&note(n));
            shown += 1;
        }
    }
    let mut k = lock(kept);
    let now = phone.now();
    k.seen.forget_old(now);
    k.save_app();
    drop(k);
    phone.widgets_changed();
    shown
}

/// The widgets' job: each widget's place fetched when it's older than 10 minutes, then drawn again.
pub fn widgets(phone: &dyn Phone, kept: &Mutex<Kept>) {
    let ids: Vec<String> = {
        let k = lock(kept);
        let mut v: Vec<String> = k
            .widgets
            .keys()
            .filter_map(|id| crate::widgets::place_for(&k, *id).map(|p| p.id.clone()))
            .collect();
        v.sort();
        v.dedup();
        v
    };
    for id in ids {
        let _ = crate::fetch::refresh(phone, kept, &id, false, &|_, _| {});
    }
    phone.widgets_changed();
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fake::{vector, Fake};
    use weather::place::Place;

    #[test]
    fn warnings_told_once_with_their_buttons() {
        let d = tempfile::tempdir().unwrap();
        let mut f = Fake::new();
        f.files = Some(d.path().to_path_buf());
        for (u, v) in [
            (
                "https://api.weather.bom.gov.au/v1/locations/rk864u/observations",
                "bom-rk864u-observations.json",
            ),
            (
                "https://api.weather.bom.gov.au/v1/locations/rk864u/forecasts/daily",
                "bom-rk864u-forecasts-daily.json",
            ),
            (
                "https://api.weather.bom.gov.au/v1/locations/rk864u/forecasts/hourly",
                "bom-rk864u-forecasts-hourly.json",
            ),
            (
                "https://api.weather.bom.gov.au/v1/locations/rk864u/warnings",
                "bom-rk864u-warnings.json",
            ),
            (
                "https://api.open-meteo.com/",
                "om-forecast-bohle-plains.json",
            ),
            (
                "https://air-quality-api.open-meteo.com/",
                "om-air-bohle-plains.json",
            ),
        ] {
            f.answer(u, &vector(v));
        }
        let mut k = Kept::open(Some(d.path()), f.now.get());
        let mut p = Place::new("b", "Bohle Plains", "QLD 4817", -19.31, 146.73);
        p.geohash = Some("rk864uf".into());
        k.places.push(p);
        k.settings.set("n_rain", &serde_json::json!(false)).unwrap();
        let kept = Mutex::new(k);
        let first = check(&f, &kept);
        let n = {
            let k = kept.lock().unwrap();
            crate::fetch::kept_weather(&k, &k.places[0], f.now.get())
                .unwrap()
                .warnings
                .len()
        };
        assert!(n > 0);
        assert_eq!(first, n, "each warning that's still on");
        if let Some(note) = f.notes.borrow().first() {
            assert!(note.open.starts_with("alerts:b:"));
            assert_eq!(note.buttons.len(), 2);
            assert!(note.buttons[1].1 == "radar:b");
        }
        f.now.set(f.now.get() + 20 * 60_000);
        assert_eq!(check(&f, &kept), 0, "told once per issue");
        assert!(f.widgets.get() >= 2);
        schedule(&f, &kept.lock().unwrap());
        assert!(f
            .jobs
            .borrow()
            .iter()
            .any(|j| j == "plenty_weather_alerts every 30"));
    }

    #[test]
    fn notification_numbers_are_javas() {
        assert_eq!(note_id("a"), 97);
        assert_eq!(note_id("ab"), 97 * 31 + 98);
    }
}
