//! Places on screen (handover §5.9, §5.10, §5.11, §6.1, §6.5): Your places from the title, Settings › Places with
//! each place's ⋮ menu, searching, Use my location with its progress window, Pick on a map, coordinates and map
//! links (short links only after yes), Import from Plenty Maps, places shared in, and Share with someone.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use std::time::Duration;

use plenty_sync::tiles::{TileCache, OSM};
use slint::{ComponentHandle, ModelRc, SharedString, VecModel};
use weather::place::Place;
use weather_logic::places::{self as rules, Text};
use weather_logic::{fill, w};

use crate::{
    ask_text, confirm, icon, menu, on, progress, say, AppPhone, ListPickAction, ListPickItem,
    MapSt, MapTile, PlaceCard, Ui, WeatherWindow,
};

/// Opens Your places (from the title, the empty screen, the Add a place shortcut).
pub(crate) fn open_picker(win: &WeatherWindow, st: &mut Ui, phone: &dyn AppPhone, adding: bool) {
    win.set_places_from(if win.get_screen() == 3 {
        0
    } else {
        win.get_screen()
    });
    st.results.clear();
    win.set_place_search(SharedString::new());
    show_picker(win, st, phone);
    win.set_screen(3);
    if adding && !st.t().places.iter().any(|p| p.mine) {
        // the empty screen's Add a place: Use my location first
    }
}

fn adds(st: &Ui, all: bool) -> ModelRc<ListPickAction> {
    let t = st.t();
    let mut v = Vec::new();
    if all || !t.places.iter().any(|p| p.mine) {
        v.push(("mine", "my_location", w("w_use_my_location")));
    }
    if !t.own.osm_off {
        v.push(("map", "map", w("w_pick_on_map")));
    }
    v.push(("paste", "link", w("w_paste_place")));
    v.push(("maps", "import", w("w_from_plenty_maps")));
    ModelRc::new(VecModel::from(
        v.into_iter()
            .map(|(id, ic, label)| ListPickAction {
                id: id.into(),
                icon: icon(ic),
                label: label.into(),
            })
            .collect::<Vec<_>>(),
    ))
}

fn result_items(st: &Ui) -> ModelRc<ListPickItem> {
    ModelRc::new(VecModel::from(
        st.results
            .iter()
            .enumerate()
            .map(|(i, p)| ListPickItem {
                id: i.to_string().into(),
                icon: icon("place"),
                has_icon: true,
                name: p.name.clone().into(),
                line: p.area.clone().into(),
                value: SharedString::new(),
                picture: slint::Image::default(),
                has_picture: false,
                chosen: false,
                spoken: format!("{}, {}", p.name, p.area).into(),
            })
            .collect::<Vec<_>>(),
    ))
}

/// Shows Your places.
pub(crate) fn show_picker(win: &WeatherWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let region = st.region(phone);
    let (rows, showing) = {
        let t = st.t();
        (
            weather_logic::views::place_rows(&t, &region, phone.now()),
            t.place().map(|p| p.id.clone()),
        )
    };
    let items: Vec<ListPickItem> = rows
        .into_iter()
        .map(|(id, name, line, last)| {
            let chosen = showing.as_deref() == Some(id.as_str());
            let mine = id == weather::place::MINE;
            let item = plenty_ui::list_pick::Item::new(&id, &name, &line)
                .value(last.as_ref().map_or("", |(_, t)| t.as_str()))
                .chosen(chosen);
            ListPickItem {
                spoken: item.spoken().into(),
                id: id.into(),
                icon: icon(if mine { "my_location" } else { "place" }),
                has_icon: true,
                name: name.into(),
                line: line.into(),
                value: last
                    .as_ref()
                    .map(|(_, t)| t.clone())
                    .unwrap_or_default()
                    .into(),
                picture: last.as_ref().map(|(p, _)| icon(p)).unwrap_or_default(),
                has_picture: last.is_some(),
                chosen,
            }
        })
        .collect();
    win.set_pick_items(ModelRc::new(VecModel::from(items)));
    win.set_pick_results(result_items(st));
    win.set_pick_adds(adds(st, false));
}

/// Shows Settings › Places.
pub(crate) fn show_places(win: &WeatherWindow, st: &mut Ui, _phone: &dyn AppPhone) {
    let t = st.t();
    let showing = t.place().map(|p| p.id.clone());
    let cards: Vec<PlaceCard> = t
        .places
        .iter()
        .map(|p| PlaceCard {
            id: p.id.clone().into(),
            name: p.name.clone().into(),
            line: rules::line(p).into(),
            mine: p.mine,
            showing: showing.as_deref() == Some(p.id.as_str()),
        })
        .collect();
    drop(t);
    win.set_place_cards(ModelRc::new(VecModel::from(cards)));
    win.set_pick_results(result_items(st));
    win.set_pick_adds(adds(st, true));
    win.set_w_places_note(w("wa_places_note").into());
}

/// Opens Settings › Places.
pub(crate) fn open_places(win: &WeatherWindow, st: &mut Ui, phone: &dyn AppPhone) {
    st.results.clear();
    win.set_place_search(SharedString::new());
    win.set_pick_status(SharedString::new());
    show_places(win, st, phone);
    win.set_screen(4);
}

fn search(win: &WeatherWindow, st: &mut Ui, phone: &dyn AppPhone, q: &str) {
    st.searching = st.searching.wrapping_add(1);
    let run = st.searching;
    let q = q.trim().to_string();
    if q.chars().count() < 2 {
        st.results.clear();
        win.set_pick_status(SharedString::new());
        win.set_pick_results(result_items(st));
        return;
    }
    win.set_pick_status(w("w_searching").into());
    let worker = phone.worker();
    let weak = win.as_weak();
    // a moment's pause after typing, so each letter isn't a search
    slint::Timer::single_shot(Duration::from_millis(350), move || {
        crate::later(weak.clone(), move |_win, st, _phone| {
            if st.searching != run {
                return;
            }
            std::thread::spawn(move || {
                let found = rules::search(worker.as_ref(), &q);
                crate::later(weak, move |win, st, _phone| {
                    if st.searching != run {
                        return;
                    }
                    match found {
                        Ok(list) => {
                            win.set_pick_status(
                                if list.is_empty() {
                                    w("w_no_results")
                                } else {
                                    String::new()
                                }
                                .into(),
                            );
                            st.results = list;
                        }
                        Err(e) => {
                            st.results.clear();
                            win.set_pick_status(e.into());
                        }
                    }
                    win.set_pick_results(result_items(st));
                });
            });
        });
    });
}

/// Adds a place, shows it on Today and fetches its weather.
pub(crate) fn add(win: &WeatherWindow, st: &mut Ui, phone: &dyn AppPhone, p: Place) {
    let said = {
        let mut t = st.t();
        let (_, said) = rules::add(&mut t, p, phone.now());
        said
    };
    phone.run_job(weather_logic::alerts::SYNC_JOB, true);
    st.wx = None;
    st.failed = None;
    st.results.clear();
    win.set_place_search(SharedString::new());
    // added from Settings › Places' Pick on a map: back to that list, where it now is (Back from the main screen
    // after it closed the app; Screens, 18 Dec 2026)
    if win.get_screen() == 6 && st.map_from == 4 {
        st.map = None;
        show_places(win, st, phone);
        win.set_screen(4);
        say(win, Some(said));
        phone.widgets_changed();
        return;
    }
    st.tab = 0;
    win.set_screen(0);
    crate::tabs::refresh(win, st, phone, false);
    say(win, Some(said));
    phone.widgets_changed();
}

/// Names a point away from the screen (BOM's nearest place in Australia; at most 6 seconds), then adds it.
fn name_and_add(
    win: &WeatherWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    lat: f64,
    lon: f64,
    label: Option<String>,
) {
    st.progress_run = st.progress_run.wrapping_add(1);
    let run = st.progress_run;
    progress(win, &w("w_add_place"), &w("w_naming"));
    let osm = !st.t().own.osm_off;
    let worker = phone.worker();
    let weak = win.as_weak();
    std::thread::spawn(move || {
        let p = rules::name_point(worker.as_ref(), lat, lon, label.as_deref(), osm);
        crate::later(weak, move |win, st, phone| {
            if st.progress_run != run {
                return;
            }
            win.set_dialog(0);
            add(win, st, phone, p);
        });
    });
}

/// Text typed, pasted or shared in: a spot is named and added; a short link asks first; nothing says so.
pub(crate) fn from_text(
    win: &WeatherWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    text: &str,
    shared: bool,
) {
    match rules::read_text(text) {
        Text::Spot(lat, lon, label) => name_and_add(win, st, phone, lat, lon, label),
        Text::Short(owner, link) => {
            st.short_link = Some((link, weather::maplinks::label(text)));
            confirm(
                win,
                st,
                "lookup",
                &w("w_lookup_title"),
                &fill("w_lookup_text", &[&owner]),
                &w("w_lookup_yes"),
                &w("cancel"),
                false,
            );
            win.set_confirm_other(w("w_lookup_other").into());
        }
        Text::Nothing => say(
            win,
            Some(w(if shared {
                "w_shared_none"
            } else {
                "w_paste_none"
            })),
        ),
    }
}

/// Look it up: one request to the link's owner.
pub(crate) fn look_up(win: &WeatherWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let Some((link, label)) = st.short_link.take() else {
        return;
    };
    let owner = weather::maplinks::needs_lookup(&link)
        .unwrap_or("the link's owner")
        .to_string();
    st.progress_run = st.progress_run.wrapping_add(1);
    let run = st.progress_run;
    progress(
        win,
        &w("w_lookup_title"),
        &fill(
            "w_step_of",
            &["1", "2", &fill("w_lookup_opening", &[&owner])],
        ),
    );
    let worker = phone.worker();
    let weak = win.as_weak();
    std::thread::spawn(move || {
        let spot = worker.look_up(&link);
        crate::later(weak, move |win, st, phone| {
            if st.progress_run != run {
                return;
            }
            win.set_dialog(0);
            match spot {
                Some((lat, lon)) => name_and_add(win, st, phone, lat, lon, label),
                None => confirm(
                    win,
                    st,
                    "",
                    &w("w_lookup_failed_title"),
                    &w("w_lookup_failed"),
                    &w("w_ok"),
                    "",
                    false,
                ),
            }
        });
    });
}

/// Enter coordinates or paste a map link (the clipboard's link filled in when it has one).
pub(crate) fn ask_paste(win: &WeatherWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let clip = phone
        .paste()
        .filter(|c| {
            weather::maplinks::parse(c).is_some() || weather::maplinks::needs_lookup(c).is_some()
        })
        .map(|c| c.trim().to_string())
        .unwrap_or_default();
    ask_text(
        win,
        st,
        "paste",
        &w("w_paste_place"),
        &w("w_paste_text"),
        &w("w_paste_place"),
        &w("w_paste_hint"),
        &w("w_paste_info"),
        &clip,
        false,
    );
    win.set_text_main(w("w_add").into());
}

// ---------------------------------------------------------------- My location

/// Use my location: the reason first, then Android's question.
pub(crate) fn use_location(win: &WeatherWindow, st: &mut Ui, phone: &dyn AppPhone) {
    if phone.location_allowed() {
        locate(win, st, phone, true);
    } else {
        confirm(
            win,
            st,
            "allow_location",
            &w("w_location_title"),
            &w("w_location_why"),
            &w("w_allow"),
            &w("cancel"),
            false,
        );
    }
}

/// Android answered the location question (the app came back).
pub(crate) fn location_answered(win: &WeatherWindow, st: &mut Ui, phone: &dyn AppPhone) {
    if phone.location_allowed() {
        locate(win, st, phone, true);
    } else {
        say(win, Some(w("w_location_denied")));
    }
}

/// Finds where the phone is and adds (or moves) My location. `asked`: the person tapped Use my location.
pub(crate) fn locate(win: &WeatherWindow, st: &mut Ui, phone: &dyn AppPhone, asked: bool) {
    if !phone.location_on() {
        if asked {
            confirm(
                win,
                st,
                "location_settings",
                &w("w_location_off_title"),
                &w("w_location_off"),
                &w("w_open_location_settings"),
                &w("cancel"),
                false,
            );
        }
        return;
    }
    st.progress_run = st.progress_run.wrapping_add(1);
    let run = st.progress_run;
    if asked {
        progress(
            win,
            &w("w_add_place"),
            &fill("w_step_of", &["1", "2", &w("w_finding")]),
        );
    }
    let mine = st.t().places.iter().find(|p| p.mine).cloned();
    let osm = !st.t().own.osm_off;
    // a rough location for the weather services (Privacy and security, on to start): about a suburb, never the house
    let rough_on = st.t().shared.rough_location;
    let worker = phone.worker();
    let weak = win.as_weak();
    std::thread::spawn(move || {
        let at = worker
            .locate()
            .map(|(lat, lon)| plenty_privacy::rough::for_outside(rough_on, lat, lon));
        let weak2 = weak.clone();
        if asked {
            crate::later(weak2, move |win, st, _| {
                if st.progress_run == run && win.get_dialog() == 31 {
                    win.set_pg_line(fill("w_step_of", &["2", "2", &w("w_naming")]).into());
                }
            });
        }
        let found = at.map(|(lat, lon)| {
            rules::mine_at(
                worker.as_ref(),
                if asked { None } else { mine.as_ref() },
                lat,
                lon,
                osm,
            )
        });
        crate::later(weak, move |win, st, phone| {
            if asked && st.progress_run != run {
                return;
            }
            if asked {
                win.set_dialog(0);
            }
            match found {
                Ok(Some(p)) => {
                    {
                        let mut t = st.t();
                        rules::set_mine(&mut t, p, asked);
                    }
                    if asked {
                        st.tab = 0;
                        win.set_screen(0);
                    }
                    st.wx = None;
                    crate::tabs::refresh(win, st, phone, false);
                    phone.widgets_changed();
                }
                Ok(None) => {}
                Err(e) => {
                    if asked {
                        say(win, Some(e));
                    }
                }
            }
        });
    });
}

/// My location follows the phone: once per open, while allowed, it moves after 2 km.
pub(crate) fn check_mine(win: &WeatherWindow, st: &mut Ui, phone: &dyn AppPhone) {
    if st.mine_checked || !phone.location_allowed() || !st.t().places.iter().any(|p| p.mine) {
        return;
    }
    st.mine_checked = true;
    locate(win, st, phone, false);
}

// ---------------------------------------------------------------- the ⋮ menu, sharing

fn place_menu(win: &WeatherWindow, st: &mut Ui, id: &str) {
    st.menu_for = Some(id.to_string());
    menu(
        win,
        &[
            (w("w_share_place"), false, false),
            (w("w_move_up"), false, false),
            (w("w_move_down"), false, false),
            (w("w_remove"), false, true),
        ],
    );
}

/// The ⋮ menu's choice (PlentyMenu calls `closed()` before `picked(i)`, so the place is kept apart).
pub(crate) fn menu_picked(win: &WeatherWindow, st: &mut Ui, phone: &dyn AppPhone, i: usize) {
    let Some(id) = st.menu_for.take() else { return };
    let Some(p) = st.t().places.iter().find(|p| p.id == id).cloned() else {
        return;
    };
    match i {
        0 => share(win, st, &p),
        1 | 2 => {
            {
                let mut t = st.t();
                rules::shift(&mut t, &id, if i == 1 { -1 } else { 1 }, phone.now());
            }
            phone.run_job(weather_logic::alerts::SYNC_JOB, true);
            show_places(win, st, phone);
        }
        _ => {
            st.menu_for = Some(id);
            confirm(
                win,
                st,
                "remove",
                &fill("w_remove_title", &[&p.name]),
                &w("w_remove_text"),
                &w("w_remove"),
                &w("cancel"),
                true,
            );
        }
    }
}

/// Removes the place the menu was for (to the bin, unless it's My location).
pub(crate) fn remove(win: &WeatherWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let Some(id) = st.menu_for.take() else { return };
    {
        let mut t = st.t();
        rules::remove(&mut t, &id, phone.now());
    }
    phone.run_job(weather_logic::alerts::SYNC_JOB, true);
    phone.widgets_changed();
    st.wx = None;
    crate::tabs::reload(st, phone);
    show_places(win, st, phone);
}

/// Share with someone: a QR code of the place's `geo:` link, or Send another way (nothing through a server).
pub(crate) fn share(win: &WeatherWindow, st: &mut Ui, p: &Place) {
    let link = weather::place::geo_link(p);
    if let Some((wd, ht, px)) = plenty_ui::qr::rgba(&link, 6) {
        let buf = slint::SharedPixelBuffer::<slint::Rgba8Pixel>::clone_from_slice(&px, wd, ht);
        win.set_qr(slint::Image::from_rgba8(buf));
    }
    st.menu_for = Some(p.id.clone());
    win.set_qr_title(w("w_share_place").into());
    win.set_qr_label(p.name.clone().into());
    win.set_qr_hint(w("wa_share_hint").into());
    win.set_qr_other(w("wa_send_another_way").into());
    win.set_dialog(9);
}

// ---------------------------------------------------------------- Pick on a map

fn cache(phone: &dyn AppPhone) -> TileCache {
    let dir = phone
        .cache()
        .or_else(|| phone.files())
        .unwrap_or_else(std::env::temp_dir);
    TileCache::new(
        &dir,
        OSM,
        &weather::check::user_agent(weather_logic::VERSION),
    )
}

/// Opens Pick on a map at the place showing.
pub(crate) fn open_map(win: &WeatherWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let (lat, lon) = st.t().place().map_or((-25.0, 134.0), |p| (p.lat, p.lon));
    let zoom = if st.t().place().is_some() { 11.0 } else { 4.0 };
    st.map = Some(MapSt {
        view: plenty_ui::map::MapView::new(lat, lon, zoom, 400.0, 600.0),
        tiles: HashMap::new(),
        fetching: false,
        named: None,
    });
    win.set_map_has_pin(false);
    win.set_map_name(SharedString::new());
    win.set_map_line(w("w_tap_map_first").into());
    win.set_map_problem(SharedString::new());
    // where Back and Add go after: Settings › Places when it was opened there
    st.map_from = win.get_screen();
    win.set_screen(6);
    show_map(win, st, phone);
}

pub(crate) fn show_map(win: &WeatherWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let Some(m) = st.map.as_mut() else { return };
    let c = cache(phone);
    let mut out = Vec::new();
    let mut missing = Vec::new();
    for t in m.view.tiles(OSM.max_zoom) {
        let key = (t.z, t.x, t.y);
        if let std::collections::hash_map::Entry::Vacant(e) = m.tiles.entry(key) {
            if let Some(img) = c
                .kept(t.z, t.x, t.y)
                .and_then(|p| std::fs::read(p).ok())
                .and_then(|b| weather_logic::picture::decode(&b))
            {
                e.insert(crate::image_of(&img));
            }
        }
        match m.tiles.get(&key) {
            Some(img) => out.push(MapTile {
                image: img.clone(),
                left: t.left as f32,
                top: t.top as f32,
                size: t.size as f32,
            }),
            None => missing.push(key),
        }
    }
    if m.tiles.len() > 200 {
        m.tiles.clear();
    }
    win.set_map_tiles(ModelRc::new(VecModel::from(out)));
    match m.view.pin_on_screen() {
        Some((x, y)) => {
            win.set_map_has_pin(true);
            win.set_map_pin_x(x as f32);
            win.set_map_pin_y(y as f32);
        }
        None => win.set_map_has_pin(false),
    }
    if missing.is_empty() || m.fetching {
        return;
    }
    // one at a time (OpenStreetMap's tile policy), on a thread
    m.fetching = true;
    let weak = win.as_weak();
    let dir = phone
        .cache()
        .or_else(|| phone.files())
        .unwrap_or_else(std::env::temp_dir);
    std::thread::spawn(move || {
        let c = TileCache::new(
            &dir,
            OSM,
            &weather::check::user_agent(weather_logic::VERSION),
        );
        let failed = missing
            .iter()
            .filter(|(z, x, y)| c.get(*z, *x, *y).is_err())
            .count();
        let _ = c.tidy(2000);
        crate::later(weak, move |win, st, phone| {
            if let Some(m) = st.map.as_mut() {
                m.fetching = false;
            }
            if failed > 0 {
                win.set_map_problem(w("wa_map_offline").into());
            }
            if win.get_screen() == 6 {
                show_map(win, st, phone);
            }
        });
    });
}

pub(crate) fn wire(win: &WeatherWindow, st: &Rc<RefCell<Ui>>, phone: &Rc<dyn AppPhone>) {
    on!(win, st, phone, on_place_searched, |q| {
        let mut s = st.borrow_mut();
        search(&win, &mut s, phone.as_ref(), &q);
    });
    on!(win, st, phone, on_place_picked, |id| {
        let mut s = st.borrow_mut();
        let i = s.t().places.iter().position(|p| p.id == id.as_str());
        if let Some(i) = i {
            win.set_screen(0);
            crate::tabs::go_to(&win, &mut s, phone.as_ref(), i);
        }
    });
    on!(win, st, phone, on_result_picked, |i| {
        let mut s = st.borrow_mut();
        let p = i
            .parse::<usize>()
            .ok()
            .and_then(|i| s.results.get(i).cloned());
        if let Some(p) = p {
            if p.geohash.is_some() || !p.in_australia() {
                add(&win, &mut s, phone.as_ref(), p);
            } else {
                let label = Some(p.name.clone());
                name_and_add(&win, &mut s, phone.as_ref(), p.lat, p.lon, label);
            }
        }
    });
    on!(win, st, phone, on_add_picked, |id| {
        let mut s = st.borrow_mut();
        match id.as_str() {
            "mine" => use_location(&win, &mut s, phone.as_ref()),
            "map" => open_map(&win, &mut s, phone.as_ref()),
            "paste" => ask_paste(&win, &mut s, phone.as_ref()),
            _ => {
                let body = format!(
                    "{}\n\n1. {}\n2. {}\n3. {}\n\n{}",
                    w("w_from_plenty_maps_intro"),
                    w("w_from_plenty_maps_1"),
                    w("w_from_plenty_maps_2"),
                    w("w_from_plenty_maps_3"),
                    w("w_from_plenty_maps_note")
                );
                confirm(
                    &win,
                    &mut s,
                    "plenty_maps",
                    &w("w_from_plenty_maps"),
                    &body,
                    &w("w_ok"),
                    "",
                    false,
                );
                win.set_confirm_other(w("wa_open_plenty_maps").into());
            }
        }
    });
    on!(win, st, phone, on_change_order, || {
        let mut s = st.borrow_mut();
        open_places(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_places_back, || {
        let mut s = st.borrow_mut();
        crate::settings::show(&win, &mut s, phone.as_ref());
        win.set_screen(1);
    });
    on!(win, st, phone, on_place_more, |id| {
        let mut s = st.borrow_mut();
        place_menu(&win, &mut s, &id);
    });
    on!(win, st, phone, on_qr_other_pressed, || {
        let mut s = st.borrow_mut();
        let p = s
            .menu_for
            .take()
            .and_then(|id| s.t().places.iter().find(|p| p.id == id).cloned());
        if let Some(p) = p {
            phone.share_text(&p.name, &weather::place::share_text(&p));
        }
    });
    on!(win, st, phone, on_pg_cancel, || {
        let mut s = st.borrow_mut();
        s.progress_run = s.progress_run.wrapping_add(1);
    });
    // Pick on a map
    on!(win, st, phone, on_map_back, || {
        let mut s = st.borrow_mut();
        s.map = None;
        if s.map_from == 4 {
            show_places(&win, &mut s, phone.as_ref());
            win.set_screen(4);
            return;
        }
        win.set_screen(win.get_places_from().max(0));
        if win.get_screen() == 6 {
            win.set_screen(0);
        }
        crate::refresh_screen(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_map_size, |wd, ht| {
        let mut s = st.borrow_mut();
        if let Some(m) = s.map.as_mut() {
            m.view.resize(f64::from(wd), f64::from(ht));
        }
        show_map(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_map_moved, |dx, dy| {
        let mut s = st.borrow_mut();
        if let Some(m) = s.map.as_mut() {
            m.view.drag(f64::from(dx), f64::from(dy));
        }
        show_map(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_map_zoomed, |f, x, y| {
        let mut s = st.borrow_mut();
        if let Some(m) = s.map.as_mut() {
            m.view.zoom_by(f64::from(f), f64::from(x), f64::from(y));
        }
        show_map(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_map_searched, |q| {
        // a place found by name moves the map there
        let worker = phone.worker();
        let weak = win.as_weak();
        let q = q.to_string();
        let _ = &st;
        std::thread::spawn(move || {
            let found = rules::search(worker.as_ref(), &q)
                .ok()
                .and_then(|l| l.into_iter().next());
            crate::later(weak, move |win, st, phone| {
                if let (Some(p), Some(m)) = (found, st.map.as_mut()) {
                    m.view.centre_on(p.lat, p.lon);
                    show_map(win, st, phone);
                }
            });
        });
    });
    on!(win, st, phone, on_map_tapped, |x, y| {
        let mut s = st.borrow_mut();
        let Some((lat, lon)) = s
            .map
            .as_mut()
            .map(|m| m.view.tap(f64::from(x), f64::from(y)))
        else {
            return;
        };
        win.set_map_problem(SharedString::new());
        win.set_map_name(SharedString::new());
        win.set_map_line(plenty_ui::map::pin_line(lat, lon).into());
        if let Some(m) = s.map.as_mut() {
            m.named = None;
        }
        show_map(&win, &mut s, phone.as_ref());
        let osm = !s.t().own.osm_off;
        let worker = phone.worker();
        let weak = win.as_weak();
        std::thread::spawn(move || {
            let p = rules::name_point(worker.as_ref(), lat, lon, None, osm);
            crate::later(weak, move |win, st, _| {
                if let Some(m) = st.map.as_mut() {
                    if m.view.pin == Some((lat, lon)) {
                        win.set_map_name(p.name.clone().into());
                        m.named = Some(p);
                    }
                }
            });
        });
    });
    on!(win, st, phone, on_map_add, || {
        let mut s = st.borrow_mut();
        let Some(m) = s.map.as_ref() else { return };
        match (m.view.pin, m.named.clone()) {
            (Some(_), Some(p)) => {
                s.map = None;
                add(&win, &mut s, phone.as_ref(), p);
            }
            (Some((lat, lon)), None) => {
                s.map = None;
                name_and_add(&win, &mut s, phone.as_ref(), lat, lon, None);
            }
            (None, _) => win.set_map_problem(w("w_tap_map_first").into()),
        }
    });
}
