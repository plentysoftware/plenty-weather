//! Your data and Backups (handover §7.4, §9, on Plenty Core's pages):
//!
//! - **Choose what to export**: Your places and Settings. Places alone: Weather's own file
//!   (`plenty-weather-….json`, 0.20.4's, byte for byte); with Settings ticked too, Plenty Core's Export everything
//!   (`.plenty`) with that file and the settings file inside; Settings alone: the settings file.
//! - **Choose what to import**: any of those. Always adds; nothing is removed; never as My location; this phone's
//!   own keys never come in, and `om_mode` only back to the free service.
//! - **Backups**: Weather's file, daily or weekly, to a folder (the newest 7 or 4 kept, or the person's choice) and
//!   a locked copy on Plenty Connect; locked with the backup password when one is set.

use std::io::Cursor;

use plenty_backup::everything::{self, Entry, Info, Part};
use plenty_backup::schedule::{self, Every};
use plenty_store::takeover;
use serde_json::{json, Map, Value};
use weather::data as file;
use weather::place::{self, Place};

use crate::keep::{new_id, Kept};
use crate::w;

/// Weather's settings file: the shared settings people choose and Weather's own (never this phone's own or the key).
pub fn settings_json(k: &Kept) -> Value {
    let mut prefs = k.shared.to_prefs();
    prefs.remove("plenty_secure_screen");
    prefs.remove("plenty_screenshots_asked");
    let mut o = Map::new();
    o.insert("plenty_settings".into(), json!(1));
    o.insert("app".into(), json!(crate::APP_ID));
    o.insert("Prefs".into(), Value::Object(prefs));
    o.insert(
        weather::settings::FILE.into(),
        Value::Object(k.settings.snapshot()),
    );
    o.insert(
        weather::settings::RADAR_FILE.into(),
        json!({"km": k.radar.range()}),
    );
    Value::Object(o)
}

/// Takes a settings file (or a copy from Plenty Connect, or a Transfer): every shared setting and every Weather one
/// the rules accept. Returns how many changed.
pub fn take_settings(k: &mut Kept, v: &Value) -> usize {
    let Some(o) = v.as_object() else { return 0 };
    let mut n = crate::connect::take_look(k, o);
    if let Some(s) = o.get(weather::settings::FILE).and_then(Value::as_object) {
        n += k.settings.apply(s);
    }
    if let Some(km) = o
        .get(weather::settings::RADAR_FILE)
        .and_then(|r| r.get("km"))
        .and_then(Value::as_i64)
    {
        k.radar.set_range(km);
    }
    n
}

/// An export: (file name, media type, bytes), or None when nothing was ticked.
pub fn export(
    k: &Kept,
    with_places: bool,
    with_settings: bool,
    local: jiff::civil::DateTime,
    now_ms: i64,
) -> Option<(String, String, Vec<u8>)> {
    let name = file::file_name(local);
    let text = file_text(k);
    match (with_places, with_settings) {
        (false, false) => None,
        (true, false) => Some((name, file::MIME.into(), text.into_bytes())),
        (false, true) => Some((
            name.replace(".json", "-settings.json"),
            "application/json".into(),
            settings_json(k).to_string().into_bytes(),
        )),
        (true, true) => {
            let day = format!(
                "{:04}-{:02}-{:02}",
                local.year(),
                local.month(),
                local.day()
            );
            let data = text.into_bytes();
            let data_name = format!("data/{name}");
            let settings = settings_json(k).to_string().into_bytes();
            let parts = vec![
                Part::new(everything::DATA, &[everything::DATA], move || {
                    Ok(Entry::bytes(&data_name, data))
                }),
                Part::new(everything::SETTINGS, &[everything::SETTINGS], move || {
                    Ok(Entry::bytes("settings.json", settings))
                }),
            ];
            let info = Info {
                app: crate::APP_ID.into(),
                app_name: w("app_name"),
                version: Some(crate::VERSION.into()),
                made: now_ms,
            };
            let mut out = Cursor::new(Vec::new());
            everything::write(&mut out, parts, &info).ok()?;
            Some((
                everything::file_name("weather", &day),
                "application/octet-stream".into(),
                out.into_inner(),
            ))
        }
    }
}

/// What a file holds, for Choose what to import's ticks: (places, settings).
pub fn holds(bytes: &[u8]) -> (bool, bool) {
    let mut data = Vec::new();
    if let Ok(Some(o)) = everything::open(Cursor::new(bytes), &mut data) {
        return (!data.is_empty(), o.files.contains_key("settings.json"));
    }
    if let Ok(Value::Object(o)) = serde_json::from_slice::<Value>(bytes) {
        if o.contains_key("plenty_settings") {
            return (false, true);
        }
    }
    (true, false)
}

fn bring_places(
    k: &mut Kept,
    bytes: &[u8],
    with_settings: bool,
    now_ms: i64,
) -> Result<String, String> {
    // a place in this phone's bin stays there: the file's copy of it isn't added
    let mut here = k.places.clone();
    here.extend(k.bin.iter().filter_map(|e| binned_place(&e.data)));
    let got = file::import(bytes, &here, &mut || new_id(now_ms)).map_err(|e| e.words())?;
    let said = got.words();
    if !got.added.is_empty() {
        k.places.extend(got.added);
        k.places_changed(now_ms);
    }
    bin_back(k, bytes, now_ms);
    if with_settings {
        if let Some(s) = &got.settings {
            if k.settings.apply(s) > 0 {
                k.settings_changed(now_ms);
            }
        }
    }
    Ok(said)
}

/// Brings a file in (Choose what to import, Restore, Transfer between devices): only the parts ticked. Returns what
/// happened in words, or why it couldn't.
pub fn import(
    k: &mut Kept,
    bytes: &[u8],
    with_places: bool,
    with_settings: bool,
    now_ms: i64,
) -> Result<String, String> {
    let nothing = || plenty_ui::words::word("plenty_everything_nothing").to_string();
    let did_settings = |n: usize| {
        plenty_ui::words::word("plenty_everything_did_settings").replace("%1$d", &n.to_string())
    };
    let mut data = Vec::new();
    if let Ok(Some(o)) = everything::open(Cursor::new(bytes), &mut data) {
        let mut said = Vec::new();
        if with_places && !data.is_empty() {
            said.push(bring_places(k, &data, false, now_ms)?);
        }
        if with_settings {
            if let Some(s) = o
                .files
                .get("settings.json")
                .and_then(|b| serde_json::from_slice::<Value>(b).ok())
            {
                let n = take_settings(k, &s);
                k.settings_changed(now_ms);
                said.push(did_settings(n));
            }
        }
        k.save();
        return Ok(if said.is_empty() {
            nothing()
        } else {
            said.join("\n")
        });
    }
    if let Ok(v @ Value::Object(_)) = serde_json::from_slice::<Value>(bytes) {
        if v.get("plenty_settings").is_some() {
            if !with_settings {
                return Ok(nothing());
            }
            let n = take_settings(k, &v);
            k.settings_changed(now_ms);
            k.save();
            return Ok(did_settings(n));
        }
    }
    if !with_places {
        return Ok(nothing());
    }
    let said = bring_places(k, bytes, with_settings, now_ms)?;
    k.save();
    Ok(said)
}

/// Whether a file is locked with a password (a backup or a copy).
pub fn is_locked(bytes: &[u8]) -> bool {
    plenty_crypto::locked::is_locked(bytes)
}

/// Backups: how often.
pub fn every(k: &Kept) -> Every {
    Every::from_name(&k.own.backup_every)
}

/// How many stay in the folder.
pub fn keep(k: &Kept) -> usize {
    schedule::default_keep(every(k), k.own.backup_keep)
}

/// Whether a scheduled backup is due now: one is set, and there's somewhere for it to go.
pub fn due(k: &Kept, joined: bool, now_ms: i64) -> bool {
    let somewhere = k.own.backup_folder.is_some() || (joined && k.own.backup_to_connect);
    somewhere && schedule::due(every(k), k.own.backup_last, now_ms)
}

/// A backup: (name, bytes), Weather's own file.
pub fn backup(k: &Kept, local: jiff::civil::DateTime) -> (String, Vec<u8>) {
    (file::file_name(local), file_text(k).into_bytes())
}

/// Weather's file with the recycle bin in it (Declan, 17 December 2026: every app's backup carries the bin), as an
/// extra `bin` list that 0.20.4 and older builds leave out. With nothing in the bin it's 0.20.4's file byte for byte.
fn file_text(k: &Kept) -> String {
    if k.bin.is_empty() {
        return file::export(&k.places, &k.settings);
    }
    let mut v = file::export_json(&k.places, &k.settings);
    if let Some(o) = v.as_object_mut() {
        o.insert(
            "bin".into(),
            Value::Array(k.bin.iter().map(crate::keep::bin_json).collect()),
        );
    }
    weather::json::to_android_pretty(&v)
}

/// The place a bin entry holds.
fn binned_place(data: &str) -> Option<Place> {
    let v: Value = serde_json::from_str(data).ok()?;
    Place::from_json(&v, &mut || String::new())
}

/// Puts a file's bin entries back in the bin with the time each was removed: never as a place, never twice (one
/// with the same id in the bin, or within 2 km of a place here, stays out), and not once it has waited 30 days.
/// How many.
fn bin_back(k: &mut Kept, bytes: &[u8], now_ms: i64) -> usize {
    let bin = serde_json::from_slice::<Value>(bytes)
        .ok()
        .and_then(|v| v.get("bin").cloned());
    let Some(b) = bin.filter(|_| k.shared.use_bin) else {
        return 0;
    };
    let mut n = 0;
    for e in takeover::read_bin(&b.to_string()).unwrap_or_default() {
        let here = k.bin.iter().any(|h| h.id == e.id);
        let live = binned_place(&e.data).is_some_and(|p| {
            k.places
                .iter()
                .any(|o| weather::geo::km(o.lat, o.lon, p.lat, p.lon) < place::SAME_KM)
        });
        if here || live || e.kind != place::BIN_KIND || now_ms - e.at >= 30 * 86_400_000 {
            continue;
        }
        k.bin.push(e);
        n += 1;
    }
    k.bin.sort_by_key(|e| std::cmp::Reverse(e.at));
    n
}

/// Notes how a backup went.
pub fn noted(k: &mut Kept, made: &Result<(), String>, now_ms: i64) {
    match made {
        Ok(()) => {
            k.own.backup_last = now_ms;
            k.own.backup_problem = None;
        }
        Err(e) => k.own.backup_problem = Some(e.clone()),
    }
}

/// The Backups page (Plenty Core's), with Restore from a backup.
pub fn backups_page(
    k: &Kept,
    password: bool,
    joined: bool,
    now_ms: i64,
) -> plenty_ui::settings::Page {
    let mut p = plenty_ui::settings::backups(&plenty_ui::settings::Backups {
        folder: k.own.backup_folder.as_deref().map(folder_name),
        every: k.own.backup_every.clone(),
        password,
        joined,
        to_connect: k.own.backup_to_connect,
        last: k.own.backup_last,
        now: now_ms,
        problem: k.own.backup_problem.clone(),
        keep: keep(k),
    });
    p.sections.push(plenty_ui::settings::make::section(
        None,
        vec![plenty_ui::settings::make::action(
            &w("wa_restore"),
            Some(&w("wa_restore_info")),
            "wa_restore",
            None,
            false,
        )],
    ));
    p
}

/// A picked folder's name from its address (`…/tree/primary%3ADocuments%2FBackups` is "Backups").
pub fn folder_name(tree: &str) -> String {
    let id = tree.rsplit('/').next().unwrap_or(tree);
    let id = id
        .replace("%3A", ":")
        .replace("%2F", "/")
        .replace("%20", " ");
    let name = id.rsplit(['/', ':']).find(|s| !s.is_empty()).unwrap_or("");
    if name.is_empty() || name == "primary" {
        w("wa_phone_storage")
    } else {
        name.to_string()
    }
}

/// What's stored, for its dialog.
pub fn whats_stored(k: &Kept) -> String {
    let kept = k.places.iter().filter(|p| k.raw(&p.id).is_some()).count();
    crate::fill(
        "wa_whats_stored",
        &[
            &k.places.len().to_string(),
            &kept.to_string(),
            &k.widgets.len().to_string(),
            &k.bin.len().to_string(),
        ],
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fake::MONDAY;
    use weather::place::Place;

    fn at() -> jiff::civil::DateTime {
        jiff::civil::date(2026, 12, 14).at(9, 30, 0, 0)
    }

    #[test]
    fn everything_comes_back_and_the_key_never_goes() {
        let mut k = Kept::default();
        k.places
            .push(Place::new("c", "Cairns", "QLD", -16.92, 145.77));
        k.settings.set("unit_wind", &json!("kn")).unwrap();
        k.settings.set("om_key", &json!("secret")).unwrap();
        k.shared.choices.bold = true;
        let (name, _, bytes) = export(&k, true, true, at(), MONDAY).unwrap();
        assert!(name.ends_with(".plenty"));
        assert!(!String::from_utf8_lossy(&bytes).contains("secret"));
        assert_eq!(holds(&bytes), (true, true));
        let mut back = Kept::default();
        let said = import(&mut back, &bytes, true, true, MONDAY).unwrap();
        assert!(said.contains("Added 1 place"), "{said}");
        assert_eq!(back.settings.text("unit_wind"), "kn");
        assert!(back.shared.choices.bold);
        assert_eq!(back.settings.text("om_key"), "");
        let (name, mime, bytes) = export(&k, true, false, at(), MONDAY).unwrap();
        assert_eq!(name, "plenty-weather-2026-12-14-0930.json");
        assert_eq!(mime, "application/json");
        assert_eq!(bytes, file::export(&k.places, &k.settings).into_bytes());
        let (_, _, s) = export(&k, false, true, at(), MONDAY).unwrap();
        assert_eq!(holds(&s), (false, true));
        assert!(export(&k, false, false, at(), MONDAY).is_none());
        assert!(import(&mut back, b"junk", true, true, MONDAY).is_err());
    }

    #[test]
    fn the_bin_goes_in_the_backup_and_comes_back_to_the_bin() {
        let mut k = Kept::default();
        k.places
            .push(Place::new("c", "Cairns", "QLD", -16.92, 145.77));
        k.places
            .push(Place::new("h", "Hobart", "TAS", -42.88, 147.33));
        let gone = k.places.remove(1);
        let id = k.to_bin(&gone, MONDAY - 1000).unwrap();
        let (_, bytes) = backup(&k, at());
        let mut back = Kept::default();
        import(&mut back, &bytes, true, false, MONDAY).unwrap();
        assert_eq!(back.places.len(), 1, "the binned one isn't a place");
        assert_eq!(back.places[0].name, "Cairns");
        assert_eq!(back.bin.len(), 1, "back in the bin");
        assert_eq!(back.bin[0].id, id);
        assert_eq!(
            back.bin[0].at,
            MONDAY - 1000,
            "with the time it was removed"
        );
        import(&mut back, &bytes, true, false, MONDAY + 1000).unwrap();
        assert_eq!((back.places.len(), back.bin.len()), (1, 1), "never twice");
        // an older backup with Hobart still in it leaves it in the bin
        let mut older = Kept::default();
        older
            .places
            .push(Place::new("h", "Hobart", "TAS", -42.88, 147.33));
        let (_, old) = backup(&older, at());
        import(&mut back, &old, true, false, MONDAY + 2000).unwrap();
        assert_eq!((back.places.len(), back.bin.len()), (1, 1));
        // a month on, it stays out
        let mut late = Kept::default();
        import(
            &mut late,
            &bytes,
            true,
            false,
            MONDAY - 1000 + 30 * 86_400_000,
        )
        .unwrap();
        assert!(late.bin.is_empty());
    }

    #[test]
    fn a_file_may_only_set_the_free_service() {
        let mut k = Kept::default();
        k.settings.set("om_mode", &json!("own")).unwrap();
        let f = json!({"plenty_settings": 1, "plenty_weather": {"om_mode": "key", "om_server": "https://x"}});
        take_settings(&mut k, &f);
        assert_eq!(k.settings.text("om_mode"), "own");
        assert_eq!(k.settings.text("om_server"), "");
        take_settings(&mut k, &json!({"plenty_weather": {"om_mode": "public"}}));
        assert_eq!(k.settings.text("om_mode"), "public");
    }

    #[test]
    fn backups_follow_plenty_core() {
        let mut k = Kept::default();
        assert!(!due(&k, false, MONDAY));
        k.own.backup_every = "DAILY".into();
        assert_eq!(keep(&k), 7);
        k.own.backup_folder = Some("content://x/tree/primary%3AB".into());
        assert!(due(&k, false, MONDAY));
        noted(&mut k, &Ok(()), MONDAY);
        assert!(!due(&k, false, MONDAY + 1000));
        k.own.backup_every = "WEEKLY".into();
        assert_eq!(keep(&k), 4);
        assert_eq!(
            folder_name("content://x/tree/primary%3ADocuments%2FBackups"),
            "Backups"
        );
        assert!(backup(&k, at()).0.starts_with("plenty-weather-"));
        assert!(whats_stored(&k).contains('0'));
    }
}
