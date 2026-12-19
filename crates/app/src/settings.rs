//! Settings and everything behind it (handover §7): the shared main page with Weather's own section, Weather's own
//! pages, the widgets and a widget's setup, Plenty Connect, Other ways to sync, Your data, Backups, the bin, App
//! lock, screenshots, the connection check; first open and joining; the dialogs every screen shares.

use std::cell::RefCell;
use std::rc::Rc;

use plenty_ui::settings::{ids, Page, Row, SyncNow, Value};
use plenty_ui::shared::{Nav, Tapped};
use slint::{ComponentHandle, ModelRc, SharedString, VecModel};
use weather_logic::pages;
use weather_logic::{fill, w, ACCENT, BAR};

use crate::{
    apply_theme, ask_text, confirm, kept, on, open_colour, open_lock, say, settings_header_icon,
    settings_sections, strings, wire_colour, wire_lock, AppPhone, BinItem, CheckLine, Ui,
    WeatherWindow, APP_ICON,
};

thread_local! {
    static FILE_IN: RefCell<Option<Vec<u8>>> = const { RefCell::new(None) };
}

/// The look from Make it yours.
pub(crate) fn apply_look(win: &WeatherWindow, st: &Ui) {
    let t = st.t();
    let c = &t.shared.choices;
    apply_theme(win, c, true, BAR, ACCENT);
    win.set_long_messages(c.long_messages);
    win.set_tab_labels(c.tab_labels == 0);
}

/// Opens Settings (at a page).
pub(crate) fn open(win: &WeatherWindow, st: &mut Ui, phone: &dyn AppPhone, page: Option<&str>) {
    st.nav = Nav::default();
    if let Some(p) = page {
        st.nav.open(p);
    }
    show(win, st, phone);
    win.set_screen(1);
}

fn allowed(st: &Ui, phone: &dyn AppPhone) -> pages::Allowed {
    let r = st.region(phone);
    pages::Allowed {
        notifications: phone.notifications_allowed(),
        location: phone.location_allowed(),
        dnd: phone.dnd_allowed(),
        battery: !phone.battery_restricted(),
        metric: r.metric(),
        h24: r.use_24_hour(),
    }
}

fn own_page(st: &Ui, phone: &dyn AppPhone, id: &str) -> Option<Page> {
    if id == ids::PRIVACY {
        // Plenty Core's own page (App lock, screenshots, Going online with the privacy round's offline mode, proxy,
        // rough location and What this app sent), then Weather's Other Plenty apps
        let cx = st.ctx(phone);
        let shared = st.t().shared.clone();
        let mut nav = plenty_ui::shared::Nav::default();
        nav.open(ids::PRIVACY);
        let core = nav.page(&shared, &cx, &|_| None);
        return Some(pages::privacy_on(&st.t(), core));
    }
    let a = allowed(st, phone);
    let t = st.t();
    let client = phone.client();
    let joined = client.as_ref().is_some_and(|c| c.is_joined());
    if let Some(p) = pages::page(&t, id, a) {
        return Some(p);
    }
    match id {
        pages::WIDGET_SETUP => Some(pages::widget_setup(&t, st.widget_setup.unwrap_or(0))),
        ids::BACKUPS => Some(weather_logic::data::backups_page(
            &t,
            phone.has_backup_password(),
            joined,
            phone.now(),
        )),
        ids::CONNECT => {
            let c = client.as_ref();
            let welcome = if joined {
                None
            } else {
                st.welcome.as_ref().map(|(_, s)| {
                    (
                        s.person.clone().unwrap_or_default(),
                        s.house.clone().unwrap_or_default(),
                    )
                })
            };
            Some(plenty_ui::settings::connect(
                &plenty_ui::settings::Connect {
                    description: None,
                    // Weather's note only once joined: before, Join Plenty Connect is the first thing on the page
                    // (the note pushed it below the fold, where the screens check didn't find it, 19 Dec 2026)
                    note: joined.then(|| w("w_connect_note")),
                    joined,
                    needs_rejoin: c.is_some_and(|c| c.needs_rejoin()),
                    server: c.and_then(|c| c.server_name()),
                    person: c.and_then(|c| c.person_name()),
                    device: c.and_then(|c| c.device_name()),
                    home: c.and_then(|c| c.home()),
                    away: c.and_then(|c| c.away()),
                    encrypted: match c {
                        Some(c) if c.needs_rejoin() => plenty_ui::settings::Encrypted::Rejoin,
                        Some(c) if c.is_key_checked() => plenty_ui::settings::Encrypted::Yes,
                        Some(c) if c.is_encrypted() => plenty_ui::settings::Encrypted::Unchecked,
                        _ => plenty_ui::settings::Encrypted::No,
                    },
                    last_sync: t.own.last_sync,
                    now: phone.now(),
                    last_problem: t.own.last_problem.clone(),
                    sync_now: st.sync_now.clone(),
                    waiting_for: None,
                    every: t.own.sync_minutes,
                    kinds: pages::kinds(&t),
                    stays_here: pages::stays_here(),
                    welcome_back: welcome,
                },
            ))
        }
        ids::OTHER_SYNC
        | plenty_ui::settings::FOLDER
        | plenty_ui::settings::PHONE
        | crate::othersync::PAIR => {
            let o = plenty_ui::settings::OtherSync {
                app: w("app_name"),
                phone: false,
                folder: true,
                paired: vec![],
                running: false,
                folder_name: t
                    .own
                    .sync_folder
                    .as_deref()
                    .map(weather_logic::data::folder_name),
                lock: "none".into(),
                folder_last: t.own.folder_last,
                folder_problem: t.own.folder_problem.clone(),
                every: t.own.sync_minutes,
                now: phone.now(),
            };
            drop(t);
            crate::othersync::page(phone, id, o, joined)
        }
        _ => None,
    }
}

/// Shows the Settings page on top.
pub(crate) fn show(win: &WeatherWindow, st: &mut Ui, phone: &dyn AppPhone) {
    // Places is Weather's own screen
    if st.nav.stack.last().map(String::as_str) == Some(pages::PLACES) {
        st.nav.stack.pop();
        crate::places::open_places(win, st, phone);
        return;
    }
    let cx = st.ctx(phone);
    let (page, ic) = {
        let s = st.t().shared.clone();
        let own = |id: &str| own_page(st, phone, id);
        (
            st.nav.page(&s, &cx, &own),
            st.nav.header_icon(&s, &cx, &own),
        )
    };
    win.set_settings_title(page.title.clone().into());
    win.set_settings_header(
        if st.nav.query.trim().is_empty() {
            if st.nav.stack.is_empty() {
                w("app_home_name")
            } else {
                page.title.clone()
            }
        } else {
            String::new()
        }
        .into(),
    );
    win.set_settings_line(page.description.clone().into());
    let (img, has, is_app) = settings_header_icon(&ic, APP_ICON);
    win.set_settings_header_icon(img);
    win.set_settings_has_header_icon(has);
    win.set_settings_header_is_app(is_app);
    win.set_settings_sections(settings_sections(&page));
}

/// Opens a widget's setup (as it's added, or from Weather widgets).
pub(crate) fn open_widget_setup(win: &WeatherWindow, st: &mut Ui, phone: &dyn AppPhone, id: i64) {
    st.widget_setup = Some(id);
    {
        let mut t = st.t();
        let had = t.widgets.contains_key(&id);
        weather_logic::widgets::prefs(&mut t, id);
        if !had {
            t.save_app();
        }
    }
    phone.widgets_changed();
    weather_logic::alerts::schedule(phone, &st.t());
    open(win, st, phone, Some(pages::WIDGET_SETUP));
}

fn show_bin(win: &WeatherWindow, st: &Ui, phone: &dyn AppPhone) {
    let now = phone.now();
    let r = st.region(phone);
    let offset = weather_logic::phone::tz(phone)
        .to_offset(jiff::Timestamp::from_millisecond(now).unwrap_or(jiff::Timestamp::UNIX_EPOCH))
        .seconds()
        / 60;
    let t = st.t();
    let items: Vec<BinItem> = t
        .bin
        .iter()
        .map(|b| BinItem {
            title: if b.detail.is_empty() {
                b.title.clone()
            } else {
                format!("{} · {}", b.title, b.detail)
            }
            .into(),
            line: plenty_ui::bin::line(
                b.at,
                now,
                i64::from(offset),
                &r.date_format(),
                r.use_24_hour(),
            )
            .into(),
        })
        .collect();
    win.set_bin_items(ModelRc::new(VecModel::from(items)));
    let bw = plenty_ui::bin::words();
    win.set_bin_title(bw.title.into());
    win.set_bin_explain(bw.explain.into());
    win.set_bin_nothing(bw.nothing.into());
    win.set_bin_empty_label(bw.empty.into());
    win.set_bin_restore(bw.restore.into());
    win.set_bin_use(t.shared.use_bin);
    win.set_bin_use_label(bw.use_label.into());
    win.set_bin_use_info(bw.use_info.into());
    win.set_bin_export_label(bw.export.into());
}

/// A Settings value: What this app sends, Plenty Connect, Backups, a widget's setup, one of Weather's own, or a
/// shared one.
fn set_value(
    win: &WeatherWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    key: &str,
    v: &Value,
    row: Option<&Row>,
) {
    use weather_logic::alerts::SYNC_JOB;
    if let Some(kind) = row.and_then(Row::sends_kind) {
        let mut t = st.t();
        weather_logic::connect::set_sends(&mut t, kind, matches!(v, Value::Bool(true)));
        t.save_app();
        phone.run_job(SYNC_JOB, true);
        return;
    }
    let text = |v: &Value| match v {
        Value::Text(s) => s.clone(),
        Value::Bool(b) => b.to_string(),
        Value::Int(i) => i.to_string(),
    };
    match key {
        "sync_minutes" => {
            if let Value::Int(m) = v {
                let mut t = st.t();
                t.own.sync_minutes = *m;
                t.save_app();
                phone.every(SYNC_JOB, *m);
            }
            return;
        }
        "every" => {
            let mut t = st.t();
            t.own.backup_every = text(v);
            t.save_app();
            weather_logic::alerts::schedule(phone, &t);
            return;
        }
        "keep" => {
            if let Value::Int(n) = v {
                let mut t = st.t();
                t.own.backup_keep = usize::try_from(*n).ok();
                t.save_app();
            }
            return;
        }
        "to_connect" => {
            let mut t = st.t();
            t.own.backup_to_connect = matches!(v, Value::Bool(true));
            t.save_app();
            return;
        }
        "plenty_backup_password" => {
            if matches!(v, Value::Bool(true)) {
                st.pass_for = "backup_password".into();
                ask_password(
                    win,
                    &w("plenty_backup_password"),
                    &w("plenty_backup_password_info"),
                    &w("w_ok"),
                );
            } else {
                let _ = phone.set_backup_password(None);
            }
            return;
        }
        "unlock_timeout_duration_ms" => {
            if let Value::Int(ms) = v {
                let mut t = st.t();
                t.lock.after_ms = (*ms).max(0);
                t.save_app();
            }
            return;
        }
        "wset_place" | "wset_style" | "wset_bg" | "wset_updated" => {
            if let Some(id) = st.widget_setup {
                let what = key.trim_start_matches("wset_");
                let what = if what == "bg" { "bg" } else { what };
                let mut t = st.t();
                weather_logic::widgets::set(&mut t, id, what, &text(v));
            }
            phone.widgets_changed();
            return;
        }
        _ => {}
    }
    let set = {
        let mut t = st.t();
        let now = phone.now();
        pages::set(&mut t, key, v, now)
    };
    if set.own {
        if matches!(v, Value::Bool(true))
            && (key == "n_warnings" || key == "n_rain")
            && !phone.notifications_allowed()
        {
            phone.ask("notifications");
        }
        if key == "n_daily" && !matches!(v, Value::Int(-1)) && !phone.notifications_allowed() {
            phone.ask("notifications");
        }
        // Emergencies through Do Not Disturb need Android's permission: asked first, then Android's own page (the
        // switch went straight there, leaving the app without a word: Screens, 18 Dec 2026)
        let ask_dnd = key == "n_urgent" && matches!(v, Value::Bool(true)) && !phone.dnd_allowed();
        let t = st.t();
        if set.channels {
            weather_logic::phone::make_channels(phone, &t.settings);
        }
        if set.reschedule {
            weather_logic::alerts::schedule(phone, &t);
        }
        drop(t);
        if ask_dnd {
            confirm(
                win,
                st,
                "dnd",
                &w("wa_dnd_title"),
                &w("wa_dnd_text"),
                &w("wa_dnd_open"),
                &w("cancel"),
                false,
            );
        }
        if set.refetch {
            st.wx = None;
            st.radar.key = None;
        }
        phone.run_job(SYNC_JOB, true);
        phone.widgets_changed();
        return;
    }
    let changed = {
        let mut t = st.t();
        let c = t.shared.set(key, v);
        if c {
            let now = phone.now();
            t.settings_changed(now);
            t.save_app();
        }
        c
    };
    if changed {
        if key == "plenty_secure_screen" {
            phone.secure_screen(st.t().shared.hide_screens);
        }
        if key == "plenty_offline" || key == "plenty_proxy" {
            let problem = {
                let t = st.t();
                crate::apply_outside(phone, &t.shared)
            };
            if problem.is_some() {
                say(win, problem);
            }
        }
        if key == "plenty_widget_style" || key == "plenty_bar_color" || key == "plenty_accent_color"
        {
            phone.widgets_changed();
        }
        apply_look(win, st);
        phone.run_job(SYNC_JOB, true);
    }
}

fn ask_password(win: &WeatherWindow, title: &str, body: &str, main: &str) {
    win.set_pw_title(title.into());
    win.set_pw_body(body.into());
    win.set_pw_label(w("wa_password_label").into());
    win.set_pw_problem(SharedString::new());
    win.set_pw_main(main.into());
    win.set_pw_cancel(w("cancel").into());
    win.set_pw_text(SharedString::new());
    win.set_dialog(14);
}

fn show_pick(win: &WeatherWindow, export: bool, data: bool, settings: bool) {
    use plenty_ui::words::word;
    win.set_pick_title(
        word(if export {
            "plenty_data_choose_export"
        } else {
            "plenty_data_choose_import"
        })
        .into(),
    );
    win.set_pick_intro(
        word(if export {
            "plenty_pick_export_intro"
        } else {
            "plenty_pick_import_intro"
        })
        .into(),
    );
    win.set_pick_main(
        word(if export {
            "plenty_everything_export"
        } else {
            "plenty_everything_import"
        })
        .into(),
    );
    win.set_pick_data_label(w("w_sync_places").into());
    win.set_pick_settings_label(word("plenty_everything_part_settings").into());
    win.set_pick_has_data(data);
    win.set_pick_has_settings(settings);
    win.set_pick_data(data);
    win.set_pick_settings(settings);
    win.set_dialog(10);
}

/// Brings a file in (Choose what to import, a backup, a transfer); a locked one asks for its password first.
fn bring_in(
    win: &WeatherWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    bytes: Vec<u8>,
    data: bool,
    settings: bool,
) {
    if weather_logic::data::is_locked(&bytes) {
        st.locked_file = Some(bytes);
        st.pass_for = format!("unlock:{}{}", u8::from(data), u8::from(settings));
        ask_password(
            win,
            &w("wa_password_title"),
            "",
            &w("plenty_everything_import"),
        );
        return;
    }
    let said = {
        let mut t = st.t();
        weather_logic::data::import(&mut t, &bytes, data, settings, phone.now())
    };
    if said.is_ok() {
        phone.run_job(weather_logic::alerts::SYNC_JOB, true);
        phone.widgets_changed();
    }
    apply_look(win, st);
    say(win, Some(said.unwrap_or_else(|e| e)));
    crate::tabs::reload(st, phone);
    crate::refresh_screen(win, st, phone);
}

/// Transfer between devices' copy: to a file, or through the share sheet; locked when a password was given.
fn take_copy(
    win: &WeatherWindow,
    st: &Ui,
    phone: &dyn AppPhone,
    kind: &str,
    password: Option<String>,
) {
    let out = {
        let t = st.t();
        weather_logic::data::export(
            &t,
            true,
            true,
            weather_logic::phone::local_now(phone),
            phone.now(),
        )
    };
    let Some((mut name, mime, plain)) = out else {
        return;
    };
    let bytes = match password {
        Some(p) => match plenty_crypto::locked::lock(&p, &plain, plenty_crypto::locked::ROUNDS) {
            Ok(b) => {
                name.push_str(".locked");
                b
            }
            Err(_) => {
                say(win, Some(w("plenty_move_failed")));
                return;
            }
        },
        None => plain,
    };
    if kind == "move_share" {
        if let Err(e) = phone.share_file(&name, &mime, &bytes) {
            say(win, Some(e));
        }
    } else {
        save(win, phone, &name, &mime, bytes);
    }
}

fn save(win: &WeatherWindow, phone: &dyn AppPhone, name: &str, mime: &str, bytes: Vec<u8>) {
    let w3 = win.as_weak();
    phone.save_file(
        name,
        mime,
        bytes,
        Box::new(move |ok| {
            let _ = slint::invoke_from_event_loop(move || {
                if let (Some(win), true) = (w3.upgrade(), ok) {
                    win.set_message(w("plenty_everything_saved").into());
                }
            });
        }),
    );
}

// ---------------------------------------------------------------- the connection check

fn check_lines(st: &Ui) -> ModelRc<CheckLine> {
    ModelRc::new(VecModel::from(
        weather::check::Service::ALL
            .iter()
            .map(|svc| match st.check.iter().find(|o| o.service == *svc) {
                Some(o) => CheckLine {
                    name: svc.name().into(),
                    // the engine's ✕ isn't in the app's font: × is in every one
                    mark: if o.mark() == "✕" { "×" } else { o.mark() }.into(),
                    detail: o.detail().into(),
                    state: match o.mark() {
                        "✓" => 0,
                        "!" => 1,
                        _ => 2,
                    },
                },
                None => CheckLine {
                    name: svc.name().into(),
                    mark: "…".into(),
                    detail: svc.what().into(),
                    state: 1,
                },
            })
            .collect::<Vec<_>>(),
    ))
}

/// The connection check, for the place showing: each service fills in as it answers.
pub(crate) fn open_check(win: &WeatherWindow, st: &mut Ui, phone: &dyn AppPhone) {
    st.check.clear();
    let (place, settings) = {
        let t = st.t();
        (t.place().cloned(), t.settings.clone())
    };
    win.set_check_title(w("w_connection_check").into());
    win.set_check_intro(weather::check::intro(place.as_ref()).into());
    win.set_check_summary(SharedString::new());
    win.set_check_lines(check_lines(st));
    win.set_dialog(30);
    let worker = phone.worker();
    let weak = win.as_weak();
    std::thread::spawn(move || {
        let weak2 = weak.clone();
        let all =
            weather_logic::check::run(worker.as_ref(), place.as_ref(), &settings, &move |o| {
                let o = o.clone();
                crate::later(weak2.clone(), move |win, st, _| {
                    st.check.push(o);
                    win.set_check_lines(check_lines(st));
                });
            });
        crate::later(weak, move |win, _, _| {
            win.set_check_summary(weather::check::summary(&all).into());
        });
    });
}

// ---------------------------------------------------------------- Plenty Connect

fn show_join(
    win: &WeatherWindow,
    link: &plenty_sync::link::JoinLink,
    person: Option<&str>,
    state: &plenty_ui::join::State,
) {
    let v = plenty_ui::join::view(
        link.home.as_deref(),
        link.away.as_deref(),
        link.fingerprint.is_some(),
        person,
        state,
    );
    win.set_j_bar(w("plenty_connect").into());
    win.set_j_title(v.title.into());
    win.set_j_house(v.house.into());
    win.set_j_text(v.text.into());
    win.set_j_home_label(v.home.0.into());
    win.set_j_home(v.home.1.into());
    win.set_j_away_label(v.away.0.into());
    win.set_j_away(v.away.1.into());
    win.set_j_checked(v.checked_line.into());
    win.set_j_hint(v.name_hint.into());
    win.set_j_note(v.name_note.into());
    win.set_j_locked(v.locked_name.is_some());
    if let Some(n) = v.locked_name {
        win.set_j_name(n.into());
    }
    win.set_j_show_name(v.show_name);
    win.set_j_button(v.button.into());
    win.set_j_enabled(v.enabled);
    win.set_j_busy(matches!(
        state,
        plenty_ui::join::State::Joining | plenty_ui::join::State::Checking
    ));
    win.set_j_status(v.status.into());
}

/// Join Plenty Connect (Plenty Core 0.33.0's one join flow), from first open and Settings › Plenty Connect: "Use
/// Plenty Connect?" when another Plenty app here is joined, else Scan the QR code and Paste a join link. A scanned or
/// pasted link comes to Weather's join screen; "Yes, use Plenty Connect" joins straight away.
pub(crate) fn open_join(win: &WeatherWindow, phone: &dyn AppPhone) {
    let weak = win.as_weak();
    let join: Box<dyn Fn(plenty_sync::link::JoinLink, bool) -> Result<(), String>> =
        Box::new(move |link, now| {
            crate::later(weak.clone(), move |win, st, phone| {
                if now {
                    let first = !st.t().own.welcomed;
                    st.join_link = Some(link.clone());
                    join(win, phone, link, None, first);
                    win.set_j_status(w("wa_joining").into());
                } else {
                    start_link(win, st, phone, link);
                }
            });
            Ok(())
        });
    if let Some(host) = phone.join_host(vec![w("w_sync_places"), w("w_sync_settings")], join) {
        crate::join_open(win, host);
    }
}

/// Help: Weather's questions, then the family's (Plenty Core 0.33.0's HelpScreen).
fn open_help(win: &WeatherWindow) {
    let own = vec![
        (w("wa_help_q_bom"), w("wa_help_a_bom")),
        (w("wa_help_q_place"), w("wa_help_a_place")),
        (w("wa_help_q_alerts"), w("wa_help_a_alerts")),
    ];
    let items: Vec<crate::HelpItem> = plenty_ui::help::items(&own)
        .into_iter()
        .map(|(q, a)| crate::HelpItem {
            question: q.into(),
            answer: a.into(),
        })
        .collect();
    win.set_help_items(slint::ModelRc::new(slint::VecModel::from(items)));
    win.set_screen(13);
}

/// The join screen for a link (scanned, pasted, or opened from outside).
fn start_link(
    win: &WeatherWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    link: plenty_sync::link::JoinLink,
) {
    st.join_link = Some(link.clone());
    show_join(win, &link, None, &plenty_ui::join::State::Checking);
    win.set_screen(7);
    let Some(c) = phone.client() else { return };
    let weak = win.as_weak();
    std::thread::spawn(move || {
        let preview = c.preview(&link).ok().flatten();
        let _ = slint::invoke_from_event_loop(move || {
            if let Some(win) = weak.upgrade() {
                let person = preview.as_ref().and_then(|v| v.person.clone());
                show_join(
                    &win,
                    &link,
                    person.as_deref(),
                    &plenty_ui::join::State::Ready {
                        house: preview.map(|v| v.house),
                    },
                );
            }
        });
    });
}

fn join(
    win: &WeatherWindow,
    phone: &dyn AppPhone,
    link: plenty_sync::link::JoinLink,
    name: Option<String>,
    first_open: bool,
) {
    let Some(c) = phone.client() else {
        say(win, Some(w("wa_join_first")));
        return;
    };
    let device = phone.device_name();
    let weak = win.as_weak();
    let shown_link = link.clone();
    std::thread::spawn(move || {
        let result = c
            .join(&link, &device, name.as_deref())
            .and_then(|_| c.hello())
            .map(|_| c.server_name().unwrap_or_default())
            .map_err(|e| e.message);
        crate::later(weak, move |win, st, phone| {
            let state = match result {
                Ok(house) => {
                    let m = st.t().own.sync_minutes;
                    phone.every(weather_logic::alerts::SYNC_JOB, m);
                    phone.run_job(weather_logic::alerts::SYNC_JOB, true);
                    plenty_ui::join::State::Joined { house }
                }
                Err(e) => plenty_ui::join::State::Failed(e),
            };
            if first_open {
                win.set_screen(7);
            }
            show_join(win, &shown_link, None, &state);
        });
    });
}

/// First open's words: one screen with Join Plenty Connect.
pub(crate) fn first_open_words(win: &WeatherWindow) {
    let fo = plenty_ui::first_open::one_screen_join(&w("app_name"), &w("w_promise"));
    win.set_fo_title(fo.title.into());
    win.set_fo_body(fo.body.into());
    win.set_fo_main(fo.main.into());
    win.set_fo_second(fo.second.into());
    win.set_fo_third(fo.third.into());
    win.set_fo_link(fo.link.into());
}

fn welcomed(win: &WeatherWindow, st: &mut Ui, phone: &dyn AppPhone) {
    {
        let mut t = st.t();
        t.own.welcomed = true;
        t.save_app();
    }
    win.set_screen(0);
    crate::tabs::show(win, st, phone);
    crate::tabs::refresh(win, st, phone, false);
}

// ---------------------------------------------------------------- actions

fn do_action(win: &WeatherWindow, st: &mut Ui, phone: &dyn AppPhone, d: plenty_ui::actions::Do) {
    use plenty_ui::actions::{Do, System};
    match d {
        Do::Open(url) => phone.open_link(&url),
        Do::Copy(text) => {
            phone.copy(&text);
            say(win, Some(fill("wa_copied", &[&text])));
        }
        Do::System(s) => phone.open_system(match s {
            System::Accessibility => "accessibility",
            System::Notifications => "notifications",
            System::AppDetails => "app",
        }),
        Do::Confirm {
            title,
            body,
            button,
            danger,
            then,
        } => confirm(win, st, &then, &title, &body, &button, &w("cancel"), danger),
        // Help and Send feedback: Plenty Core 0.33.0's own pages
        Do::Help => open_help(win),
        Do::Feedback => {
            win.set_feedback_details(phone.feedback_details().into());
            win.set_feedback_from(win.get_screen());
            win.set_screen(14);
        }
        Do::ResetSettings => {
            {
                let mut t = st.t();
                // places stay: they aren't settings
                t.shared = plenty_ui::shared::Shared::default();
                t.settings.reset_all();
                let now = phone.now();
                t.settings_changed(now);
                t.save_app();
                weather_logic::alerts::schedule(phone, &t);
            }
            apply_look(win, st);
            phone.secure_screen(st.t().shared.hide_screens);
            show(win, st, phone);
        }
    }
}

fn settings_action(
    win: &WeatherWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    id: &str,
    row: Option<&Row>,
) {
    use weather_logic::alerts::{SYNC_JOB, WIDGETS_JOB};
    match id {
        "w_check" => open_check(win, st, phone),
        // asks Android to add the Radar tile (Android 13 and newer); older phones are told how (Plenty Core 0.33.0)
        "w_add_tile" => {
            let weak = win.as_weak();
            phone.request_tile(Box::new(move |added| {
                crate::later(weak, move |win, st, _phone| match added {
                    Some(true) => say(win, Some(w("wa_tile_added"))),
                    Some(false) => {}
                    None => confirm(
                        win,
                        st,
                        "",
                        &w("wa_add_tile"),
                        &w("wa_tile_how"),
                        &w("w_ok"),
                        "",
                        false,
                    ),
                });
            }));
        }
        "w_widget_add" => {
            if !phone.pin_widget() {
                confirm(
                    win,
                    st,
                    "",
                    &w("w_widget_add"),
                    &w("w_widgets_how"),
                    &w("w_ok"),
                    "",
                    false,
                );
            }
        }
        "w_widget_row" => {
            let title = row.map(|r| r.title().to_string()).unwrap_or_default();
            let id = weather_logic::widgets::rows(&st.t())
                .into_iter()
                .find(|(_, t, _)| *t == title)
                .map(|(id, _, _)| id);
            if let Some(id) = id {
                st.widget_setup = Some(id);
                st.nav.open(pages::WIDGET_SETUP);
            }
        }
        "w_widget_now" => {
            phone.run_job(WIDGETS_JOB, true);
            say(win, Some(w("w_widget_updating")));
        }
        "w_om_key" => {
            let has = !st.t().settings.text("om_key").is_empty();
            ask_text(
                win,
                st,
                "om_key",
                &w("w_om_key"),
                &w("w_om_key_info"),
                &w("w_om_key"),
                "",
                "",
                if has { "••••••••" } else { "" },
                true,
            );
        }
        "w_om_server" => {
            let now = st.t().settings.text("om_server");
            ask_text(
                win,
                st,
                "om_server",
                &w("w_om_server"),
                &w("w_om_server_info"),
                &w("w_om_server"),
                "https://",
                "",
                &now,
                false,
            );
        }
        "location" => {
            if phone.location_allowed() {
                phone.open_system("app");
            } else {
                phone.ask("location");
            }
        }
        "dnd" => phone.open_system("notification_policy"),
        "battery" => phone.open_system("battery"),
        "internet" => {}
        // Transfer between devices' Scan another device's code (joining is Plenty Core's join flow now)
        "move_scan" => {
            let w3 = win.as_weak();
            phone.scan_code(
                &w("wa_scan_prompt"),
                Box::new(move |code| {
                    let Some(code) = code else { return };
                    let _ = slint::invoke_from_event_loop(move || {
                        if let Some(win) = w3.upgrade() {
                            win.invoke_file_in(format!("move:{code}").into());
                        }
                    });
                }),
            );
        }
        // What this app sent's Clear this list (Plenty Core 0.33.0's privacy round)
        x if phone.privacy_action(x) => {}
        "sync_now" => {
            st.sync_now = SyncNow::Syncing;
            phone.run_job(SYNC_JOB, true);
        }
        "leave" => confirm(
            win,
            st,
            "leave",
            &w("plenty_connect_leave"),
            &w("wa_leave_info"),
            &w("plenty_connect_leave"),
            &w("cancel"),
            true,
        ),
        "leave_all" => confirm(
            win,
            st,
            "leave_all",
            &w("plenty_connect_leave_all"),
            &w("plenty_connect_leave_all_info"),
            &w("plenty_connect_leave_all"),
            &w("cancel"),
            true,
        ),
        "choose_folder" | "backup_folder" => {
            let k = st.k.clone();
            let w3 = win.as_weak();
            let backup = id == "backup_folder";
            phone.pick_folder(Box::new(move |tree| {
                let Some(tree) = tree else { return };
                {
                    let mut t = kept::lock(&k);
                    if backup {
                        t.own.backup_folder = Some(tree);
                        if t.own.backup_every == "OFF" {
                            t.own.backup_every = "DAILY".into();
                        }
                    } else {
                        t.own.sync_folder = Some(tree);
                    }
                    t.save_app();
                }
                let _ = slint::invoke_from_event_loop(move || {
                    if let Some(win) = w3.upgrade() {
                        win.invoke_tick();
                        win.invoke_reschedule();
                    }
                });
            }));
        }
        "folder_sync_now" => phone.run_job(SYNC_JOB, false),
        "folder_stop" => {
            let mut t = st.t();
            t.own.sync_folder = None;
            t.save_app();
        }
        "folder_lock" => say(win, Some(w("plenty_sync_folder_info"))),
        "choose_export" => {
            st.picking = Some(None);
            show_pick(win, true, true, true);
        }
        "choose_import" | "wa_restore" | "move_from_file" => {
            let w3 = win.as_weak();
            let tag = match id {
                "wa_restore" => "restore:",
                "move_from_file" => "move:",
                _ => "import:",
            };
            phone.open_file(Box::new(move |bytes| {
                let Some(bytes) = bytes else { return };
                let _ = slint::invoke_from_event_loop(move || {
                    if let Some(win) = w3.upgrade() {
                        FILE_IN.with(|f| *f.borrow_mut() = Some(bytes));
                        win.invoke_file_in(tag.into());
                    }
                });
            }));
        }
        "move_save" | "move_share" => {
            st.pass_for = format!("copy:{id}");
            ask_password(
                win,
                &w("plenty_protect_title"),
                &w("plenty_protect_body"),
                &w("w_ok"),
            );
            win.set_pw_cancel(w("plenty_protect_skip").into());
        }
        "move_nearby" => {
            let Some((host, package)) = phone.nearby() else {
                say(win, Some(w("plenty_move_no_wifi")));
                return;
            };
            let out = {
                let t = st.t();
                weather_logic::data::export(
                    &t,
                    true,
                    true,
                    weather_logic::phone::local_now(phone),
                    phone.now(),
                )
            };
            let Some((_, _, bytes)) = out else { return };
            match plenty_backup::lan::send(&host, &package, &w("app_name"), bytes) {
                Ok((offer, sender)) => {
                    if let Some((wd, ht, px)) = plenty_ui::qr::rgba(&offer.link(), 6) {
                        let buf = slint::SharedPixelBuffer::<slint::Rgba8Pixel>::clone_from_slice(
                            &px, wd, ht,
                        );
                        win.set_qr(slint::Image::from_rgba8(buf));
                    }
                    win.set_qr_title(w("plenty_move_nearby").into());
                    win.set_qr_label(w("plenty_move_nearby_qr").into());
                    win.set_qr_hint(fill("plenty_move_nearby_hint", &[&w("app_name")]).into());
                    win.set_qr_other(SharedString::new());
                    win.set_dialog(9);
                    let w3 = win.as_weak();
                    std::thread::spawn(move || {
                        let sent = sender.join().unwrap_or(false);
                        let _ = slint::invoke_from_event_loop(move || {
                            if let Some(win) = w3.upgrade() {
                                if win.get_dialog() == 9 {
                                    win.set_dialog(0);
                                }
                                if sent {
                                    win.set_message(w("plenty_move_nearby_done").into());
                                }
                            }
                        });
                    });
                }
                Err(_) => say(win, Some(w("plenty_move_no_wifi"))),
            }
        }
        "whats_stored" => {
            // Plenty Core's words and sizes (0.32.0) with Weather's own counts between them
            let own: Vec<String> = weather_logic::data::whats_stored(&st.t())
                .lines()
                .map(str::to_string)
                .collect();
            let (title, body) = plenty_ui::transfer::whats_stored(phone.files().as_deref(), &own);
            confirm(win, st, "", &title, &body, &w("w_ok"), "", false);
        }
        "backup_now" => {
            let r = crate::back_up(
                phone,
                phone.client(),
                &|t, b, n, l, keep| phone.backup_into(t, b, n, l, keep),
                &st.k,
            );
            say(
                win,
                Some(r.map(|_| w("wa_backup_made")).unwrap_or_else(|e| e)),
            );
        }
        "notifications" => {
            if phone.notifications_allowed() {
                phone.open_system("notifications");
            } else {
                phone.ask("notifications");
            }
        }
        "camera" => phone.ask("camera"),
        "android_permissions" => phone.open_system("app"),
        "app_lock" => {
            let lock = st.t().lock.clone();
            let purpose = if lock.on {
                plenty_ui::lock::Purpose::TurnOff
            } else {
                plenty_ui::lock::Purpose::TurnOn
            };
            open_lock(win, purpose, &lock);
        }
        // What this app sent's Clear this list
        "bin" => {
            show_bin(win, st, phone);
            win.set_screen(5);
        }
        other => {
            let app = st.ctx(phone).app;
            if let Some(d) = plenty_ui::actions::action(other, &app, &phone.android()) {
                do_action(win, st, phone, d);
            }
        }
    }
}

fn chose_own(win: &WeatherWindow, st: &mut Ui, phone: &dyn AppPhone, what: &str, v: &str) {
    if crate::othersync::chose(win, st, phone, what, v) {
        return;
    }
    if what == "radar" {
        crate::radar::picked(win, st, phone, v);
    }
}

fn confirmed(win: &WeatherWindow, st: &mut Ui, phone: &dyn AppPhone, what: &str) {
    if crate::othersync::confirmed(win, st, phone, what) {
        return;
    }
    match what {
        "dnd" => phone.open_system("notification_policy"),
        "remove" => crate::places::remove(win, st, phone),
        "lookup" => crate::places::look_up(win, st, phone),
        "allow_location" => {
            // allowed meanwhile (Android's own settings): Android asks nothing and the app never leaves, so go on now
            if phone.location_allowed() {
                crate::places::locate(win, st, phone, true);
            } else {
                st.want_location = true;
                phone.ask("location");
            }
        }
        "location_settings" => phone.open_system("location"),
        "leave" | "leave_all" => {
            let Some(c) = phone.client() else { return };
            let all = what == "leave_all";
            let k = st.k.clone();
            let weak = win.as_weak();
            std::thread::spawn(move || {
                let r = c.leave(all).map_err(|e| e.message);
                if r.is_ok() {
                    let mut t = kept::lock(&k);
                    weather_logic::connect::left(&mut t);
                    t.save();
                }
                let _ = slint::invoke_from_event_loop(move || {
                    if let Some(win) = weak.upgrade() {
                        win.set_message(r.map(|_| w("wa_left")).unwrap_or_else(|e| e).into());
                        win.invoke_tick();
                    }
                });
            });
            phone.every(weather_logic::alerts::SYNC_JOB, 0);
        }
        "bin_off" => {
            let mut t = st.t();
            t.shared.use_bin = false;
            t.save_app();
            drop(t);
            show_bin(win, st, phone);
        }
        "empty_bin" => {
            let mut t = st.t();
            t.bin.clear();
            t.save_app();
            drop(t);
            show_bin(win, st, phone);
        }
        "" | "plenty_maps" => {}
        other => {
            let app = st.ctx(phone).app;
            if let Some(d) = plenty_ui::actions::action(other, &app, &phone.android()) {
                do_action(win, st, phone, d);
            }
        }
    }
}

fn text_done(win: &WeatherWindow, st: &mut Ui, phone: &dyn AppPhone, text: &str) {
    let what = st.text_for.clone();
    match what.as_str() {
        "paste" => {
            win.set_dialog(0);
            crate::places::from_text(win, st, phone, text, false);
        }
        "om_key" => {
            if text == "••••••••" {
                win.set_dialog(0);
                return;
            }
            let key = text.trim();
            let kept = phone.keep_secret(
                weather_logic::keep::OM_KEY,
                Some(key).filter(|k| !k.is_empty()),
            );
            if let Err(e) = kept {
                win.set_text_problem(e.into());
                return;
            }
            win.set_dialog(0);
            {
                let mut t = st.t();
                if key.is_empty() {
                    t.settings.reset("om_key");
                } else {
                    let _ = t
                        .settings
                        .set("om_key", &serde_json::Value::String(key.into()));
                }
                t.mark_all_stale();
            }
            st.wx = None;
            show(win, st, phone);
        }
        "om_server" => match weather::settings::server_entry(text) {
            Ok(addr) => {
                win.set_dialog(0);
                {
                    let mut t = st.t();
                    if addr.is_empty() {
                        t.settings.reset("om_server");
                    } else {
                        let _ = t
                            .settings
                            .set("om_server", &serde_json::Value::String(addr));
                    }
                    t.mark_all_stale();
                    t.save_app();
                }
                st.wx = None;
                show(win, st, phone);
            }
            Err(e) => win.set_text_problem(e.into()),
        },
        _ => win.set_dialog(0),
    }
}

pub(crate) fn wire(win: &WeatherWindow, st: &Rc<RefCell<Ui>>, phone: &Rc<dyn AppPhone>) {
    wire_dialogs(win, st, phone);
    wire_settings(win, st, phone);
    wire_start(win, st, phone);
}

fn wire_dialogs(win: &WeatherWindow, st: &Rc<RefCell<Ui>>, phone: &Rc<dyn AppPhone>) {
    on!(win, st, phone, on_dialog_back, || {
        let d = win.get_dialog();
        win.set_dialog(0);
        if d == 1 {
            st.borrow_mut().choosing = None;
        }
        if d == 31 {
            let mut s = st.borrow_mut();
            s.progress_run = s.progress_run.wrapping_add(1);
        }
        if d == 5 {
            let mut s = st.borrow_mut();
            let was = s.confirming.clone();
            if crate::othersync::cancelled(was.as_deref()) {
                s.confirming = None;
            }
        }
        if d == 9 {
            crate::othersync::code_closed();
        }
    });
    on!(win, st, phone, on_qr_closed, || {
        crate::othersync::code_closed();
    });
    on!(win, st, phone, on_menu_picked, |i| {
        win.set_menu(0);
        let mut s = st.borrow_mut();
        crate::places::menu_picked(
            &win,
            &mut s,
            phone.as_ref(),
            usize::try_from(i).unwrap_or(99),
        );
    });
    on!(win, st, phone, on_chose, |i| {
        let mut s = st.borrow_mut();
        if let Some((what, values)) = s.choosing.take() {
            let Some(v) = usize::try_from(i).ok().and_then(|i| values.get(i)).cloned() else {
                return;
            };
            chose_own(&win, &mut s, phone.as_ref(), &what, &v);
            return;
        }
        let picked = s.nav.chose(usize::try_from(i).ok());
        if let Some((key, v)) = picked {
            set_value(&win, &mut s, phone.as_ref(), &key, &v, None);
            show(&win, &mut s, phone.as_ref());
        }
    });
    on!(win, st, phone, on_confirmed, || {
        let mut s = st.borrow_mut();
        let what = s.confirming.take().unwrap_or_default();
        confirmed(&win, &mut s, phone.as_ref(), &what);
    });
    on!(win, st, phone, on_confirm_cancelled, || {
        let mut s = st.borrow_mut();
        let was = s.confirming.take();
        crate::othersync::cancelled(was.as_deref());
        s.short_link = None;
    });
    on!(win, st, phone, on_confirm_other_pressed, || {
        let mut s = st.borrow_mut();
        match s.confirming.take().as_deref() {
            Some("lookup") => {
                s.short_link = None;
                crate::places::ask_paste(&win, &mut s, phone.as_ref());
            }
            // Plenty Maps opened when it's here, else its page (Plenty Core 0.33.0's apps::open)
            Some("plenty_maps") => {
                phone.open_app("org.plentysoftware.maps");
            }
            _ => {}
        }
    });
    on!(win, st, phone, on_text_done, |text| {
        let mut s = st.borrow_mut();
        text_done(&win, &mut s, phone.as_ref(), &text);
    });
    on!(win, st, phone, on_check_copy, || {
        let s = st.borrow();
        phone.copy(&weather::check::report(
            weather_logic::VERSION,
            &phone.android(),
            &s.check,
        ));
        win.set_message(w("w_copied").into());
    });
    on!(win, st, phone, on_pick_done, |data, settings| {
        let mut s = st.borrow_mut();
        win.set_dialog(0);
        match s.picking.take() {
            Some(None) => {
                let out = {
                    let t = s.t();
                    weather_logic::data::export(
                        &t,
                        data,
                        settings,
                        weather_logic::phone::local_now(phone.as_ref()),
                        phone.now(),
                    )
                };
                if let Some((name, mime, bytes)) = out {
                    save(&win, phone.as_ref(), &name, &mime, bytes);
                }
            }
            Some(Some(bytes)) => bring_in(&win, &mut s, phone.as_ref(), bytes, data, settings),
            None => {}
        }
    });
    on!(win, st, phone, on_pw_done, |text| {
        let mut s = st.borrow_mut();
        let what = s.pass_for.clone();
        if what == "backup_password" {
            if text.trim().is_empty() {
                win.set_pw_problem(w("wa_password_empty").into());
                return;
            }
            win.set_dialog(0);
            let r = phone.set_backup_password(Some(&text));
            say(&win, Some(r.map(|_| w("wa_saved")).unwrap_or_else(|e| e)));
            show(&win, &mut s, phone.as_ref());
        } else if let Some(flags) = what.strip_prefix("unlock:") {
            let Some(bytes) = s.locked_file.clone() else {
                return;
            };
            match plenty_crypto::locked::unlock(&bytes, &text) {
                Ok(plain) => {
                    win.set_dialog(0);
                    s.locked_file = None;
                    let (data, settings) = (flags.starts_with('1'), flags.ends_with('1'));
                    bring_in(&win, &mut s, phone.as_ref(), plain, data, settings);
                }
                Err(_) => win.set_pw_problem(w("wa_password_wrong").into()),
            }
        } else if let Some(kind) = what.strip_prefix("copy:") {
            win.set_dialog(0);
            take_copy(
                &win,
                &s,
                phone.as_ref(),
                kind,
                Some(text.to_string()).filter(|p| !p.is_empty()),
            );
        }
    });
    on!(win, st, phone, on_pw_cancelled, || {
        let mut s = st.borrow_mut();
        if let Some(kind) = s.pass_for.strip_prefix("copy:").map(str::to_string) {
            take_copy(&win, &s, phone.as_ref(), &kind, None);
        }
        s.locked_file = None;
    });
    on!(win, st, phone, on_reschedule, || {
        let s = st.borrow();
        weather_logic::alerts::schedule(phone.as_ref(), &s.t());
    });
    on!(win, st, phone, on_tick, || {
        let mut s = st.borrow_mut();
        crate::refresh_screen(&win, &mut s, phone.as_ref());
    });
}

fn wire_settings(win: &WeatherWindow, st: &Rc<RefCell<Ui>>, phone: &Rc<dyn AppPhone>) {
    on!(win, st, phone, on_settings_back, || {
        let mut s = st.borrow_mut();
        if s.nav.back() {
            show(&win, &mut s, phone.as_ref());
        } else {
            win.set_screen(0);
            crate::tabs::reload(&mut s, phone.as_ref());
            crate::tabs::refresh(&win, &mut s, phone.as_ref(), false);
        }
    });
    on!(win, st, phone, on_settings_searched, |q| {
        let mut s = st.borrow_mut();
        s.nav.query = q.to_string();
        show(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_settings_toggled, |sec, r, _on| {
        let mut s = st.borrow_mut();
        let cx = s.ctx(phone.as_ref());
        let row = {
            let sh = s.t().shared.clone();
            let s2 = &*s;
            s2.nav.row(
                &sh,
                &cx,
                &|id| own_page(s2, phone.as_ref(), id),
                sec as usize,
                r as usize,
            )
        };
        if let Some(row) = row {
            if let Tapped::Set(k, v) = s.nav.tap(&row) {
                set_value(&win, &mut s, phone.as_ref(), &k, &v, Some(&row));
            }
        }
        show(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_settings_tapped, |sec, r| {
        let mut s = st.borrow_mut();
        let cx = s.ctx(phone.as_ref());
        let row = {
            let sh = s.t().shared.clone();
            let s2 = &*s;
            s2.nav.row(
                &sh,
                &cx,
                &|id| own_page(s2, phone.as_ref(), id),
                sec as usize,
                r as usize,
            )
        };
        let Some(row) = row else { return };
        match s.nav.tap(&row) {
            Tapped::Opened => {
                crate::othersync::opened(&win, &s, phone.as_ref());
                let privacy = s.nav.stack.last().map(String::as_str) == Some(ids::PRIVACY);
                if privacy
                    && s.t().shared.ask_about_screenshots()
                    && !phone.can_notice_screenshots()
                {
                    s.ss_back = 1;
                    win.set_screen(9);
                }
            }
            Tapped::Choose {
                title,
                options,
                chosen,
            } => {
                win.set_choice_title(title.into());
                win.set_choice_body(SharedString::new());
                win.set_choice_index(chosen as i32);
                win.set_choice_options(strings(options));
                win.set_dialog(1);
            }
            Tapped::Set(k, v) => set_value(&win, &mut s, phone.as_ref(), &k, &v, Some(&row)),
            Tapped::Action(id) => {
                let at = usize::try_from(r).unwrap_or(usize::MAX);
                if !crate::othersync::action(&win, &mut s, phone.as_ref(), &id, at) {
                    settings_action(&win, &mut s, phone.as_ref(), &id, Some(row.base()))
                }
            }
            Tapped::Colour => {
                if let Row::Colour {
                    title,
                    key,
                    palette,
                    chosen,
                    ..
                } = row.base().clone()
                {
                    open_colour(&win, &title, key, &palette, chosen);
                }
            }
            // Transfer between devices' buttons and What's stored (Plenty Core 0.32.0)
            Tapped::Move(m) => {
                settings_action(&win, &mut s, phone.as_ref(), m.id(), Some(row.base()))
            }
            Tapped::Open(url) => phone.open_link(&url),
            // Settings › Plenty Connect's Join Plenty Connect: Plenty Core's one join flow (0.33.0)
            Tapped::Join => open_join(&win, phone.as_ref()),
            Tapped::Nothing => {}
        }
        if win.get_screen() == 1 {
            show(&win, &mut s, phone.as_ref());
        }
    });
    {
        let w2 = win.as_weak();
        let st2 = st.clone();
        let phone2 = phone.clone();
        wire_colour(win, move |key, c| {
            if let Some(win) = w2.upgrade() {
                let mut s = st2.borrow_mut();
                set_value(
                    &win,
                    &mut s,
                    phone2.as_ref(),
                    key,
                    &Value::Int(i64::from(c)),
                    None,
                );
                show(&win, &mut s, phone2.as_ref());
            }
        });
    }
    on!(win, st, phone, on_bin_restored, |i| {
        let s = st.borrow();
        let id = s
            .t()
            .bin
            .get(usize::try_from(i).unwrap_or(usize::MAX))
            .map(|b| b.id.clone());
        if let Some(id) = id {
            let back = {
                let mut t = s.t();
                let now = phone.now();
                let back = t.restore_from_bin(&id, now);
                t.save();
                back
            };
            if back {
                phone.run_job(weather_logic::alerts::SYNC_JOB, true);
            }
        }
        show_bin(&win, &s, phone.as_ref());
    });
    on!(win, st, phone, on_bin_emptied, || {
        let mut s = st.borrow_mut();
        confirm(
            &win,
            &mut s,
            "empty_bin",
            &w("plenty_bin_empty"),
            &w("plenty_bin_empty_sure"),
            &w("plenty_bin_empty"),
            &w("cancel"),
            true,
        );
    });
    on!(win, st, phone, on_bin_use_toggled, |on| {
        let mut s = st.borrow_mut();
        if on {
            let mut t = s.t();
            t.shared.use_bin = true;
            t.save_app();
            drop(t);
            show_bin(&win, &s, phone.as_ref());
        } else {
            let (title, body, button, cancel) = plenty_ui::bin::turn_off();
            confirm(
                &win, &mut s, "bin_off", &title, &body, &button, &cancel, true,
            );
            win.set_bin_use(true);
        }
    });
    on!(win, st, phone, on_bin_export, || {
        let s = st.borrow();
        let text = serde_json::Value::Array(
            s.t().bin
                .iter()
                .map(|b| serde_json::json!({"id": b.id, "kind": b.kind, "title": b.title, "detail": b.detail, "at": b.at, "data": b.data}))
                .collect(),
        )
        .to_string();
        phone.save_file(
            "plenty-weather-bin.json",
            "application/json",
            text.into_bytes(),
            Box::new(|_| {}),
        );
    });
    on!(win, st, phone, on_file_in, |tag| {
        let mut s = st.borrow_mut();
        let tag = tag.to_string();
        if let Some(code) = tag.strip_prefix("move:").filter(|c| !c.is_empty()) {
            let Some(offer) = plenty_backup::lan::Offer::parse(code) else {
                say(&win, Some(w("plenty_move_not_understood")));
                return;
            };
            let w3 = win.as_weak();
            std::thread::spawn(move || {
                let mut got = Vec::new();
                let r = plenty_backup::lan::receive(&offer, &mut got);
                let _ = slint::invoke_from_event_loop(move || {
                    if let Some(win) = w3.upgrade() {
                        match r {
                            Ok(()) => {
                                FILE_IN.with(|f| *f.borrow_mut() = Some(got));
                                win.invoke_file_in("move:".into());
                            }
                            Err(e) => win.set_message(e.to_string().into()),
                        }
                    }
                });
            });
            return;
        }
        let Some(bytes) = FILE_IN.with(|f| f.borrow_mut().take()) else {
            return;
        };
        match tag.as_str() {
            "import:" => {
                let (data, settings) = weather_logic::data::holds(&bytes);
                if weather_logic::data::is_locked(&bytes) || !settings || !data {
                    bring_in(&win, &mut s, phone.as_ref(), bytes, true, true);
                } else {
                    s.picking = Some(Some(bytes));
                    show_pick(&win, false, data, settings);
                }
            }
            "restore:" | "move:" => {
                bring_in(&win, &mut s, phone.as_ref(), bytes, true, tag == "move:")
            }
            "first:" => {
                bring_in(&win, &mut s, phone.as_ref(), bytes, true, true);
                welcomed(&win, &mut s, phone.as_ref());
            }
            _ => {}
        }
    });
}

fn wire_start(win: &WeatherWindow, st: &Rc<RefCell<Ui>>, phone: &Rc<dyn AppPhone>) {
    on!(win, st, phone, on_fo_start, || {
        let mut s = st.borrow_mut();
        welcomed(&win, &mut s, phone.as_ref());
        if let Some(text) = s.pending_place.take() {
            crate::places::from_text(&win, &mut s, phone.as_ref(), &text, true);
        }
    });
    on!(win, st, phone, on_fo_backup, || {
        let w3 = win.as_weak();
        phone.open_file(Box::new(move |bytes| {
            let Some(bytes) = bytes else { return };
            let _ = slint::invoke_from_event_loop(move || {
                if let Some(win) = w3.upgrade() {
                    FILE_IN.with(|f| *f.borrow_mut() = Some(bytes));
                    win.invoke_file_in("first:".into());
                }
            });
        }));
    });
    on!(win, st, phone, on_fo_join, || {
        let _ = &st;
        open_join(&win, phone.as_ref());
    });
    // Help's More help on the web (the app's page on plentysoftware.org), and Send feedback's Email it and Report
    // on GitHub (Plenty Core 0.33.0)
    on!(win, st, phone, on_help_web, || {
        let app = st.borrow().ctx(phone.as_ref()).app;
        if let Some(plenty_ui::actions::Do::Open(url)) =
            plenty_ui::actions::action("help_web", &app, &phone.android())
        {
            phone.open_link(&url);
        }
    });
    on!(
        win,
        st,
        phone,
        on_feedback_send,
        |email, message, details| {
            let app = st.borrow().ctx(phone.as_ref()).app;
            let form = plenty_ui::feedback::Form::new(&app, &phone.feedback_details());
            let link = if email {
                form.email(message.as_str(), details)
            } else {
                form.github(message.as_str(), details)
            };
            match link {
                Some(l) => phone.open_link(&l),
                None => say(
                    &win,
                    Some(plenty_ui::words::word("plenty_core_feedback_empty").to_string()),
                ),
            }
        }
    );
    on!(win, st, phone, on_fo_link_pressed, || {
        phone.open_link(plenty_ui::first_open::PRIVACY_URL);
    });
    on!(win, st, phone, on_join_back, || {
        let mut s = st.borrow_mut();
        if s.t().own.welcomed {
            open(&win, &mut s, phone.as_ref(), Some(ids::CONNECT));
        } else {
            win.set_screen(2);
        }
    });
    on!(win, st, phone, on_join_pressed, || {
        let mut s = st.borrow_mut();
        let Some(link) = s.join_link.clone() else {
            return;
        };
        if win.get_j_button() == plenty_ui::words::word("plenty_got_it") {
            if s.t().own.welcomed {
                open(&win, &mut s, phone.as_ref(), Some(ids::CONNECT));
            } else {
                welcomed(&win, &mut s, phone.as_ref());
            }
            return;
        }
        let name = win.get_j_name().trim().to_string();
        let given = if win.get_j_locked() || name.is_empty() {
            None
        } else {
            Some(name)
        };
        show_join(&win, &link, None, &plenty_ui::join::State::Joining);
        join(&win, phone.as_ref(), link, given, false);
    });
    // App lock
    {
        let st_get = st.clone();
        let st_put = st.clone();
        let w2 = win.as_weak();
        let phone2 = phone.clone();
        let phone3 = phone.clone();
        wire_lock(
            win,
            move || st_get.borrow().t().lock.clone(),
            move |lock, outcome| {
                let Ok(mut s) = st_put.try_borrow_mut() else {
                    return;
                };
                {
                    let mut t = s.t();
                    t.lock = lock;
                    t.save_app();
                }
                if let Some(win) = w2.upgrade() {
                    if let Some(plenty_ui::lock::Outcome::On(said)) = outcome {
                        win.set_message(said.as_str().into());
                    }
                    if win.get_screen() == 1 {
                        show(&win, &mut s, phone3.as_ref());
                    }
                }
            },
            move |then| phone2.ask_fingerprint(Box::new(move |a| then(a == 1))),
        );
    }
    // Blocked for privacy: after a screenshot was tried, asked once
    on!(win, st, phone, on_check_screenshot, || {
        let ask = st.borrow().t().shared.ask_about_screenshots();
        if !ask || !phone.screenshot_tried() {
            return;
        }
        st.borrow_mut().ss_back = win.get_screen();
        win.set_screen(9);
    });
    for allow in [true, false] {
        let w2 = win.as_weak();
        let st = st.clone();
        let phone = phone.clone();
        let answer = move || {
            let Some(win) = w2.upgrade() else { return };
            let Ok(mut s) = st.try_borrow_mut() else {
                return;
            };
            let hide = {
                let mut t = s.t();
                t.shared.answer_screenshots(allow);
                t.save_app();
                t.shared.hide_screens
            };
            phone.secure_screen(hide);
            win.set_screen(s.ss_back);
            if s.ss_back == 1 {
                show(&win, &mut s, phone.as_ref());
            }
        };
        if allow {
            win.on_ss_allowed(answer);
        } else {
            win.on_ss_kept_off(answer);
        }
    }
}
