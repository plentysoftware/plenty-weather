//! Test vectors: real answers from Open-Meteo and BOM's FTP (fetched once, 14 December 2026), BOM-shaped answers,
//! and Weather files and `places.json` exactly as 0.20.4 writes them, read here and written back out byte for byte.
//! See `vectors/README.md` for where each came from.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing
)]

use weather::forecast::{combine_with, Raw};
use weather::model::{Condition, DaySource};
use weather::place::{read_list, write_list, Place};
use weather::settings::Settings;
use weather::time::{instant, zone};
use weather::{bom, data, ftp, openmeteo, radar, screen, today, units::Units};

const OM_AITKENVALE: &str = include_str!("vectors/om-forecast-aitkenvale.json");
const OM_ACCESS: &str = include_str!("vectors/om-forecast-aitkenvale-access-g.json");
const OM_LONDON: &str = include_str!("vectors/om-forecast-london.json");
const AIR_AITKENVALE: &str = include_str!("vectors/om-air-aitkenvale.json");
const AIR_LONDON: &str = include_str!("vectors/om-air-london.json");
const SEARCH_TSV: &str = include_str!("vectors/om-search-townsville.json");
const SEARCH_NONE: &str = include_str!("vectors/om-search-nothing.json");
const BOM_SEARCH: &str = include_str!("vectors/bom-search-aitkenvale.json");
const BOM_OBS: &str = include_str!("vectors/bom-rk86kv-observations.json");
const BOM_DAILY: &str = include_str!("vectors/bom-rk86kv-forecasts-daily.json");
const BOM_HOURLY: &str = include_str!("vectors/bom-rk86kv-forecasts-hourly.json");
const BOM_WARNINGS: &str = include_str!("vectors/bom-rk86kv-warnings.json");
const BOM_TEXT: &str = include_str!("vectors/bom-warning-QLD_RC022_IDQ21035.json");
const FTP_WELCOME: &str = include_str!("vectors/ftp-welcome.txt");
const FTP_SESSION: &str = include_str!("vectors/ftp-session.txt");
const FTP_NLST: &str = include_str!("vectors/ftp-nlst-radar-idr106.txt");
const FRAME: &[u8] = include_bytes!("vectors/IDR1063.T.202612140814.png");
const FILE_0_20_4: &str = include_str!("vectors/plenty-weather-2026-12-14-0930.json");
const FILE_OLD: &str = include_str!("vectors/plenty-weather-2025-03-01-0700-old.json");
const PLACES_JSON: &str = include_str!("vectors/places.json");

/// When the Open-Meteo answers were fetched (their `current.time`).
const FETCHED: i64 = 1_797_236_100_000;

fn ids() -> impl FnMut() -> String {
    let mut n = 0;
    move || {
        n += 1;
        format!("new-{n}")
    }
}

fn aitkenvale() -> Place {
    let mut p = Place::new("p", "Aitkenvale", "QLD 4814", -19.26, 146.82);
    p.geohash = Some("rk86kvu".into());
    p
}

#[test]
fn open_meteo_forecast_as_it_really_comes() {
    let f = openmeteo::parse_forecast(OM_AITKENVALE).unwrap();
    assert_eq!(f.timezone.as_deref(), Some("Australia/Brisbane"));
    assert_eq!(f.hours.len(), 48);
    assert_eq!(f.days.len(), 14);
    assert_eq!(f.next_hour.len(), 8);
    let n = f.now.unwrap();
    assert_eq!(n.temp_c, Some(29.0));
    assert_eq!(n.observed_at, Some(FETCHED));
    assert_eq!(n.code, Condition::MostlyClear);
    assert!(n.visibility_km.is_some() && n.wind_point.is_some());
    assert!(f.days.iter().all(|d| d.source == DaySource::Models));
    assert_eq!(f.days[0].date, 1_797_170_400_000);
    // a model with no "current" for this place still gives its hours
    let a = openmeteo::parse_forecast(OM_ACCESS).unwrap();
    let an = a.now.unwrap();
    assert_eq!((an.temp_c, an.code), (None, Condition::Unknown));
    assert_eq!(a.hours.len(), 48);
    let l = openmeteo::parse_forecast(OM_LONDON).unwrap();
    assert_eq!(l.timezone.as_deref(), Some("Europe/London"));
    assert_eq!(l.now.unwrap().code, Condition::LightShowers);
}

#[test]
fn the_request_matches_what_was_fetched() {
    let u = openmeteo::forecast_url(&openmeteo::Endpoint::public(), -19.26, 146.82, "best_match");
    assert!(u.starts_with("https://api.open-meteo.com/v1/forecast?latitude=-19.2600&longitude=146.8200&current=temperature_2m,"));
    assert!(u.ends_with("&forecast_days=14&forecast_hours=48&forecast_minutely_15=8&past_minutely_15=0&timezone=auto&timeformat=unixtime"));
}

#[test]
fn air_and_search_as_they_really_come() {
    let a = openmeteo::parse_air(AIR_AITKENVALE).unwrap();
    assert_eq!((a.index, a.pm25), (Some(40), Some(9.0)));
    assert_eq!((a.pollen_grass, a.pollen_tree), (None, None));
    let l = openmeteo::parse_air(AIR_LONDON).unwrap();
    assert_eq!(l.index, Some(36));
    assert_eq!(l.pollen_tree, Some(0.0));
    let p = openmeteo::parse_search(SEARCH_TSV);
    assert_eq!(p.len(), 6);
    assert_eq!(
        (p[0].id.as_str(), p[0].name.as_str(), p[0].area.as_str()),
        ("om-2146142", "Townsville", "Queensland, Australia")
    );
    assert_eq!(p[0].timezone.as_deref(), Some("Australia/Brisbane"));
    assert!(openmeteo::parse_search(SEARCH_NONE).is_empty());
}

#[test]
fn bom_answers() {
    let f = bom::parse_search(BOM_SEARCH);
    assert_eq!(f[0].geohash, "rk86kvu");
    assert_eq!(f[0].postcode.as_deref(), Some("4814"));
    let n = bom::parse_observations(BOM_OBS, false).unwrap();
    assert_eq!(
        (n.temp_c, n.humidity, n.wind_from),
        (Some(28.4), Some(66), Some(45.0))
    );
    assert_eq!(n.station.as_deref(), Some("Townsville"));
    let tz = zone("Australia/Brisbane").unwrap();
    let d = bom::parse_daily(BOM_DAILY, &tz);
    assert_eq!(d.len(), 7);
    assert_eq!(Some(d[0].date), instant("2026-12-13T14:00:00Z"));
    assert_eq!(d[0].min_c, None);
    assert_eq!(d[2].code, Condition::Storm);
    assert_eq!(d[0].fire_danger.as_deref(), Some("Moderate"));
    assert_eq!(bom::parse_hourly(BOM_HOURLY).len(), 72);
    let w = bom::parse_warnings(BOM_WARNINGS);
    assert_eq!(w.len(), 3);
    assert_eq!(w[0].kind, "storm");
    assert_eq!(w[1].kind, "flood");
    assert_eq!(w[2].kind, "marine");
    let t = bom::parse_warning_text(BOM_TEXT).unwrap();
    assert!(t.starts_with("IDQ21035\nAustralian Government Bureau of Meteorology\nQueensland\nSevere Thunderstorm Warning\n"));
    assert!(t.contains("• Damaging winds\n• Large hailstones"));
    assert!(t.ends_with("Townsville, Ingham & Ayr."));
}

#[test]
fn every_source_put_together() {
    let raw = Raw {
        bom_obs: Some(BOM_OBS.into()),
        bom_daily: Some(BOM_DAILY.into()),
        bom_hourly: Some(BOM_HOURLY.into()),
        bom_warnings: Some(BOM_WARNINGS.into()),
        om: Some(OM_AITKENVALE.into()),
        air: Some(AIR_AITKENVALE.into()),
        fetched_at: FETCHED,
        problems: vec![],
    };
    let w = combine_with(&aitkenvale(), &raw, true, true, FETCHED);
    assert_eq!(w.zone, "Australia/Brisbane");
    let n = w.now.clone().unwrap();
    assert_eq!(n.temp_c, Some(28.4));
    assert_eq!(n.code, Condition::MostlyClear);
    assert!(n.pressure_hpa.is_some());
    assert_eq!(
        w.days.iter().filter(|d| d.source == DaySource::Bom).count(),
        7
    );
    assert_eq!(w.days.first().unwrap().source, DaySource::Bom);
    assert_eq!(w.days.last().unwrap().source, DaySource::Models);
    assert!(w.days.len() >= 13);
    assert_eq!(w.hours.len(), 48);
    // the expired wind warning and the cancelled one are gone; the major one is first
    assert_eq!(w.warnings.len(), 2);
    assert_eq!(w.warnings[0].level, "major");
    assert_eq!(w.credits.len(), 5);
    let u = Units::default();
    let tiles = screen::tiles(
        &weather::settings::TILES,
        &w,
        &u,
        FETCHED,
        &zone(&w.zone).unwrap(),
        false,
    );
    assert_eq!(tiles.len(), 11);
    let row = today::row(true, Some(&aitkenvale()), Some(&w), false).unwrap();
    assert_eq!(row.temp, Some(28));
    assert_eq!(
        row.warning.as_deref(),
        Some("Severe Thunderstorm Warning for Herbert and Lower Burdekin")
    );
    // only Open-Meteo (outside Australia, or BOM off)
    let london = Place::new("l", "London", "", 51.5074, -0.1278);
    let lw = combine_with(
        &london,
        &Raw {
            om: Some(OM_LONDON.into()),
            air: Some(AIR_LONDON.into()),
            ..Raw::default()
        },
        true,
        true,
        FETCHED,
    );
    assert_eq!(lw.zone, "Europe/London");
    assert_eq!(lw.days.len(), 14);
    assert!(screen::tile_for(
        "pollen",
        &lw,
        &u,
        FETCHED,
        &zone("Europe/London").unwrap(),
        false
    )
    .is_some());
}

#[test]
fn bom_ftp_as_it_really_talks() {
    let welcome = ftp::replies(FTP_WELCOME).unwrap();
    assert_eq!(welcome.len(), 1);
    assert_eq!(welcome[0].code, 220);
    assert!(welcome[0]
        .text
        .starts_with("Welcome to the Bureau of Meteorology FTP service."));
    let mut login = ftp::Login::new();
    assert_eq!(
        login.on_reply(welcome[0].clone()),
        Ok(ftp::Action::Send("USER anonymous".into()))
    );
    let server: String = FTP_SESSION
        .lines()
        .filter_map(|l| l.strip_prefix("< "))
        .map(|l| format!("{l}\r\n"))
        .collect();
    let r = ftp::replies(&server).unwrap();
    let codes: Vec<u16> = r.iter().map(|x| x.code).collect();
    assert_eq!(
        codes,
        vec![331, 230, 257, 250, 250, 250, 227, 200, 213, 150, 226, 227, 200, 550]
    );
    assert_eq!(ftp::pasv_port(&r[6]), Ok(180 * 256 + 209));
    let mut t = ftp::Transfer::get("IDR1063.T.202612140814.png").unwrap();
    t.on_reply(r[6].clone()).unwrap();
    t.data_opened().unwrap();
    assert_eq!(
        t.on_reply(r[9].clone()),
        Ok(ftp::Action::ReadData { max: ftp::MAX_FILE })
    );
    t.data(FRAME).unwrap();
    t.data_done().unwrap();
    let ftp::Action::Finished(bytes) = t.on_reply(r[10].clone()).unwrap() else {
        panic!()
    };
    assert_eq!(bytes.len(), 1705);
    assert!(radar::is_png(&bytes));
    let names = ftp::parse_listing(FTP_NLST.as_bytes());
    let frames = radar::frames(
        &names,
        "IDR1063",
        radar::time_of("IDR1063.T.202612140816.png").unwrap(),
    );
    assert_eq!(frames.last().unwrap().name, "IDR1063.T.202612140814.png");
    assert!(frames.len() <= radar::LOOP_MAX && frames.len() >= 6);
    assert!(frames.iter().all(|f| f.name.starts_with("IDR1063.T.")));
}

#[test]
fn a_0_20_4_file_comes_in_whole_and_goes_back_byte_for_byte() {
    let got = data::import(FILE_0_20_4.as_bytes(), &[], &mut ids()).unwrap();
    assert_eq!(got.words(), "Added 4 places");
    let mut s = Settings::new();
    assert_eq!(s.apply(got.settings.as_ref().unwrap()), 12);
    assert_eq!(s.text("om_mode"), "public");
    assert_eq!(s.int("n_daily"), 390);
    assert_eq!(s.text("unit_wind"), "kn");
    // 0.20.4 wrote om_mode "key" from its own phone; a file can't turn on the paid service here
    assert!(!s.values().contains_key("om_mode"));
    // the places as they were, ids aside (a file's places are added with new ids)
    let places: Vec<Place> = read_list(
        &serde_json::to_string(
            &serde_json::from_str::<serde_json::Value>(FILE_0_20_4).unwrap()["places"],
        )
        .unwrap(),
        &mut ids(),
    );
    assert_eq!(places.len(), 4);
    assert_eq!(places[3].lon, 146.0);
    // written back exactly as 0.20.4 writes it
    let mut same = Settings::from_map(got.settings.as_ref().unwrap());
    same.set("om_mode", &serde_json::json!("key")).unwrap();
    assert_eq!(data::export(&places, &same), FILE_0_20_4);
}

#[test]
fn an_older_file_reads_with_care() {
    let mut mine = Place::new("mine", "My location", "", -19.26, 146.82);
    mine.mine = true;
    let got = data::import(FILE_OLD.as_bytes(), &[mine], &mut ids()).unwrap();
    // My location's spot is already here; Brisbane once (the second within 2 km); 0, 0 left out
    assert_eq!(got.added.len(), 1);
    let b = &got.added[0];
    assert_eq!(
        (b.id.as_str(), b.name.as_str(), b.lat),
        ("new-1", "27.47° S, 153.03° E", -27.4698)
    );
    assert!(!b.mine);
    let mut s = Settings::new();
    s.apply(got.settings.as_ref().unwrap());
    assert_eq!(s.values().keys().collect::<Vec<_>>(), vec!["src_forecast"]);
    assert_eq!(s.text("om_key"), "");
    assert_eq!(s.int("selected"), 0);
}

#[test]
fn places_json_both_ways() {
    let list = read_list(PLACES_JSON, &mut ids());
    assert_eq!(list.len(), 3);
    assert!(list[0].mine);
    assert_eq!(list[2].timezone.as_deref(), Some("Europe/London"));
    assert_eq!(write_list(&list), PLACES_JSON);
}
