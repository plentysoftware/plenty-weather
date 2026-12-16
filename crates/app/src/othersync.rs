//! Settings › Plenty Connect › Other ways to sync › Sync with another device (0.20.4's, through `PlentySync`): pairing
//! by QR code with the six-digit check, the paired devices, pairings from the other Plenty apps here, Sync now and
//! Unpair, on Plenty Core's runner (`plenty_sync::phone::runner`), as Plenty Recipes and Little Joey do. It carries
//! exactly what Weather syncs, `weather_logic::devices`'s two records (your places and the settings that travel), and
//! What this app sends filters them both ways. While the phone is joined to Plenty Connect it waits (Plenty Connect
//! keeps the same records in step then). Sync through a folder stays Weather's own (`weather_logic::devices`'s
//! `folder_round`); this module only adds the device to Other ways to sync's page. The phone's side (the Keystore,
//! the Wi-Fi, the other apps' pairings) is the shell's, through [`AppPhone`].

use std::cell::RefCell;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use plenty_sync::family::PairOffer;
use plenty_sync::phone::runner::{self, PairProblem, Ran};
use plenty_ui::settings::{self, ids, make, OtherSync, Page, Row, Section};
use slint::{ComponentHandle, SharedString};
use weather_logic::{fill, w};

use crate::{confirm, later, say, AppPhone, Ui, WeatherWindow};

/// The pairing page's id (Plenty Core's `pair_page`).
pub(crate) const PAIR: &str = "pair";

/// The QR code's dialog.
const QR_DIALOG: i32 = 9;

/// What the pages remember while they're open (the screen's thread only).
#[derive(Default)]
struct Here {
    /// Stops the code being shown.
    pair_stop: Option<Arc<AtomicBool>>,
    /// The person's answer to "Check the code".
    pair_answer: Option<std::sync::mpsc::Sender<bool>>,
    /// Pairings in the other Plenty apps here, with the app's name, and when they were looked up.
    offers: Vec<(PairOffer, String)>,
    offers_at: i64,
    looking: bool,
    /// The pairing being unpaired, or the offer being used.
    unpairing: Option<String>,
    /// A sync started from the page is running.
    running: bool,
}

thread_local! {
    static HERE: RefCell<Here> = RefCell::new(Here::default());
}

fn here<R>(f: impl FnOnce(&mut Here) -> R) -> R {
    HERE.with(|h| f(&mut h.borrow_mut()))
}

fn now_ms() -> i64 {
    crate::now_ms()
}

/// Problems pairing, in words.
fn problem_words(p: &PairProblem) -> String {
    match p {
        PairProblem::NoWifi => w("plenty_sync_no_wifi"),
        PairProblem::NotACode => w("plenty_sync_not_a_code"),
        PairProblem::OtherApp(a) => fill("plenty_sync_other_app", &[a]),
        PairProblem::CantConnect => w("plenty_sync_cant_connect"),
        PairProblem::Itself => w("plenty_sync_itself"),
        PairProblem::NotPaired | PairProblem::Stopped => w("plenty_sync_not_paired"),
    }
}

// ---------------------------------------------------------------- when it runs

/// The next background sync with the paired devices, at the next whole interval on the clock (so paired devices
/// meet), while any device is paired and the phone isn't joined to Plenty Connect.
pub(crate) fn schedule(phone: &dyn AppPhone, minutes: i64, joined: bool) {
    let Some(keep) = phone.sync_keep() else {
        return;
    };
    if !joined && !keep.pairs(now_ms()).is_empty() {
        phone.run_later(
            weather_logic::devices::JOB,
            weather_logic::devices::next_in(now_ms(), minutes),
        );
    }
}

// ---------------------------------------------------------------- pages

/// Other ways to sync's pages (`o` has the folder's side, from what Weather keeps), or None. `joined`: the phone is
/// joined to Plenty Connect.
pub(crate) fn page(phone: &dyn AppPhone, id: &str, mut o: OtherSync, joined: bool) -> Option<Page> {
    if let Some(keep) = phone.sync_keep() {
        let now = now_ms();
        let s = keep.status();
        o.phone = true;
        o.paired = keep
            .pairs(now)
            .into_iter()
            .map(|p| settings::Paired {
                last: s.pair_sync.get(&p.id).copied().unwrap_or(0),
                problem: s.pair_problem.get(&p.id).cloned(),
                name: p.name,
            })
            .collect();
        o.running = here(|h| h.running) || runner::running(&keep);
    }
    match id {
        ids::OTHER_SYNC => {
            let mut p = settings::other_sync(&o);
            if o.phone && joined {
                p.sections
                    .push(make::section(None, vec![make::note(&w("wa_pair_joined"))]));
            }
            Some(p)
        }
        settings::FOLDER => Some(settings::folder_sync(&o)),
        settings::PHONE if o.phone => {
            let mut p = settings::phone_sync(&o);
            let offers = here(|h| h.offers.clone());
            if !offers.is_empty() {
                let rows = offers
                    .iter()
                    .map(|(o, app)| Row::Action {
                        title: if o.pairing.name.is_empty() {
                            "?".into()
                        } else {
                            o.pairing.name.clone()
                        },
                        info: Some(fill("plenty_sync_offer_info", &[app])),
                        id: "use_offer",
                        value: Some(w("plenty_sync_offer_use")),
                        danger: false,
                        icon: None,
                    })
                    .collect();
                // after the paired devices
                let at = p.sections.len().min(2);
                p.sections.insert(
                    at,
                    Section {
                        label: Some(w("plenty_sync_offers")),
                        rows,
                    },
                );
            }
            if joined {
                p.sections.insert(
                    0,
                    make::section(None, vec![make::note(&w("wa_pair_joined"))]),
                );
            }
            Some(p)
        }
        PAIR if o.phone => Some(settings::pair_page(&w("app_name"))),
        _ => None,
    }
}

/// The device page was opened: looks up the other apps' pairings (away from the screen) when older than a few
/// seconds, and shows them once found.
pub(crate) fn opened(win: &WeatherWindow, st: &Ui, phone: &dyn AppPhone) {
    if st.nav.stack.last().map(String::as_str) != Some(settings::PHONE) {
        return;
    }
    let Some(keep) = phone.sync_keep() else {
        return;
    };
    if here(|h| h.looking || now_ms() - h.offers_at < 5_000) {
        return;
    }
    here(|h| h.looking = true);
    let mine: Vec<String> = keep
        .pairs(now_ms())
        .into_iter()
        .chain(keep.unpaired(now_ms()))
        .map(|p| p.id)
        .collect();
    let weak = win.as_weak();
    phone.pair_offers(
        mine,
        Box::new(move |found| {
            later(weak, move |win, st, phone| {
                let named: Vec<(PairOffer, String)> = found
                    .into_iter()
                    .map(|o| {
                        let app = phone.app_label(&o.from).unwrap_or_else(|| o.from.clone());
                        (o, app)
                    })
                    .collect();
                let changed = here(|h| {
                    let before: Vec<String> =
                        h.offers.iter().map(|(o, _)| o.pairing.id.clone()).collect();
                    let after: Vec<String> =
                        named.iter().map(|(o, _)| o.pairing.id.clone()).collect();
                    h.offers = named;
                    h.offers_at = now_ms();
                    h.looking = false;
                    before != after
                });
                if changed && win.get_screen() == 1 {
                    crate::settings::show(win, st, phone);
                }
            });
        }),
    );
}

// ---------------------------------------------------------------- actions

/// An action on the device pages; `row` is the tapped row's place in its section. True when it was one of these.
pub(crate) fn action(
    win: &WeatherWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    id: &str,
    row: usize,
) -> bool {
    match id {
        "pair" => st.nav.open(PAIR),
        "phone_sync_now" => sync_now(win, st, phone),
        "pair_show" => pair_show(win, phone),
        "pair_scan" => {
            if !phone.camera_allowed() {
                phone.ask("camera");
            }
            let weak = win.as_weak();
            phone.scan_code(
                &w("plenty_sync_scan_prompt"),
                Box::new(move |code| {
                    let Some(code) = code else { return };
                    later(weak, move |win, _st, phone| pair_scan(win, phone, code));
                }),
            );
        }
        "unpair" => unpair(win, phone, row),
        "use_offer" => {
            let Some((o, app)) = here(|h| h.offers.get(row).cloned()) else {
                return true;
            };
            here(|h| h.unpairing = Some(o.pairing.id.clone()));
            confirm(
                win,
                st,
                "use_offer",
                &fill("plenty_sync_offer_title", &[&o.pairing.name]),
                &fill(
                    "plenty_sync_offer_body",
                    &[&app, &w("app_name"), &o.pairing.name],
                ),
                &w("plenty_sync_offer_use"),
                &w("cancel"),
                false,
            );
        }
        _ => return false,
    }
    true
}

fn unpair(win: &WeatherWindow, phone: &dyn AppPhone, row: usize) {
    let Some(keep) = phone.sync_keep() else {
        return;
    };
    let Some(p) = keep.pairs(now_ms()).into_iter().nth(row) else {
        return;
    };
    here(|h| h.unpairing = Some(p.id.clone()));
    let name = p.name.clone();
    let weak = win.as_weak();
    phone.pair_used_by(
        p.id.clone(),
        Box::new(move |others| {
            later(weak, move |win, st, _phone| {
                let title = fill("plenty_sync_unpair_title", &[&name]);
                let body = fill("plenty_sync_unpair_body", &[&name]);
                if others.is_empty() {
                    confirm(
                        win,
                        st,
                        "unpair_here",
                        &title,
                        &body,
                        &w("plenty_sync_unpair"),
                        &w("cancel"),
                        true,
                    );
                } else {
                    crate::choose(
                        win,
                        st,
                        "unpair_how",
                        &title,
                        &body,
                        vec![
                            (
                                "everywhere".into(),
                                format!(
                                    "{} ({})",
                                    w("plenty_sync_unpair_everywhere"),
                                    fill(
                                        "plenty_sync_unpair_everywhere_info",
                                        &[&others.len().to_string()]
                                    )
                                ),
                            ),
                            (
                                "here".into(),
                                fill("plenty_sync_unpair_here", &[&w("app_name")]),
                            ),
                        ],
                        "here",
                    );
                }
            });
        }),
    );
}

/// A confirm dialog's main button. True when it was one of these.
pub(crate) fn confirmed(
    win: &WeatherWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    what: &str,
) -> bool {
    if !["pair_yes", "unpair_here", "use_offer"].contains(&what) {
        return false;
    }
    let Some(keep) = phone.sync_keep() else {
        return true;
    };
    match what {
        "pair_yes" => {
            if let Some(tx) = here(|h| h.pair_answer.take()) {
                let _ = tx.send(true);
            }
            say(win, Some(w("plenty_sync_waiting")));
        }
        "unpair_here" => {
            if let Some(id) = here(|h| h.unpairing.take()) {
                keep.remove_pair(&id, true, now_ms());
                // the other device is told the next time they meet
                sync_quietly(phone);
            }
            crate::settings::show(win, st, phone);
        }
        _ => {
            let id = here(|h| h.unpairing.take());
            let offer = here(|h| {
                let o = h
                    .offers
                    .iter()
                    .find(|(o, _)| Some(&o.pairing.id) == id.as_ref())
                    .cloned();
                h.offers.retain(|(o, _)| Some(&o.pairing.id) != id.as_ref());
                o
            });
            if let Some((o, _)) = offer {
                match runner::use_pairing(&keep, &o.pairing, now_ms()) {
                    Err(e) => say(win, Some(e)),
                    Ok(()) => sync_now(win, st, phone),
                }
            }
            crate::settings::show(win, st, phone);
        }
    }
    true
}

/// A confirm dialog's other button, or Back (`was`: what it was for). True when it was one of these.
pub(crate) fn cancelled(was: Option<&str>) -> bool {
    match was {
        Some("pair_yes") => {
            if let Some(tx) = here(|h| h.pair_answer.take()) {
                let _ = tx.send(false);
            }
            true
        }
        Some("unpair_here" | "use_offer") => {
            here(|h| h.unpairing = None);
            true
        }
        _ => false,
    }
}

/// A choice made for these pages. True when it was one of these.
pub(crate) fn chose(
    win: &WeatherWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    what: &str,
    v: &str,
) -> bool {
    if what != "unpair_how" {
        return false;
    }
    let Some(keep) = phone.sync_keep() else {
        return true;
    };
    if let Some(id) = here(|h| h.unpairing.take()) {
        keep.remove_pair(&id, true, now_ms());
        if v == "everywhere" {
            phone.unpair_everywhere(id);
        }
        sync_quietly(phone);
    }
    crate::settings::show(win, st, phone);
    true
}

/// A sync in the background soon (an unpairing is told to the other device).
fn sync_quietly(phone: &dyn AppPhone) {
    phone.other_sync(runner::QUICK_MS, false, Box::new(|_| {}));
}

/// Sync now with the paired devices.
fn sync_now(win: &WeatherWindow, st: &mut Ui, phone: &dyn AppPhone) {
    if here(|h| h.running) {
        return;
    }
    if phone.client().is_some_and(|c| c.is_joined()) {
        say(win, Some(w("wa_pair_joined")));
        return;
    }
    here(|h| h.running = true);
    say(win, Some(w("plenty_sync_syncing")));
    crate::settings::show(win, st, phone);
    let weak = win.as_weak();
    phone.other_sync(
        runner::NOW_MS,
        true,
        Box::new(move |ran: Ran| {
            later(weak, move |win, st, phone| {
                here(|h| h.running = false);
                say(
                    win,
                    Some(ran.problem.unwrap_or_else(|| w("plenty_sync_done"))),
                );
                let minutes = st.t().own.sync_minutes;
                schedule(phone, minutes, false);
                if ran.changed > 0 {
                    crate::tabs::reload(st, phone);
                }
                crate::refresh_screen(win, st, phone);
            });
        }),
    );
}

// ---------------------------------------------------------------- pairing

fn checker(weak: slint::Weak<WeatherWindow>) -> Box<dyn Fn(String, String) -> bool + Send + Sync> {
    Box::new(move |name, code| {
        let (tx, rx) = std::sync::mpsc::channel::<bool>();
        later(weak.clone(), move |win, st, _phone| {
            here(|h| h.pair_answer = Some(tx));
            // the code has been used: it goes, and both people check the six digits
            if win.get_dialog() == QR_DIALOG {
                win.set_dialog(0);
            }
            let (title, body, yes, no) = settings::pair_check(&name, &code);
            confirm(win, st, "pair_yes", &title, &body, &yes, &no, false);
        });
        rx.recv_timeout(std::time::Duration::from_secs(180))
            .unwrap_or(false)
    })
}

fn paired(win: &WeatherWindow, st: &mut Ui, phone: &dyn AppPhone, r: Result<String, PairProblem>) {
    here(|h| {
        h.pair_stop = None;
        h.pair_answer = None;
    });
    if win.get_dialog() == QR_DIALOG {
        win.set_dialog(0);
    }
    match r {
        Ok(name) => {
            let name = if name.is_empty() {
                w("plenty_sync_phone")
            } else {
                name
            };
            // back to the device page
            if st.nav.stack.last().map(String::as_str) == Some(PAIR) {
                st.nav.stack.pop();
            }
            if win.get_screen() == 1 {
                crate::settings::show(win, st, phone);
            }
            // both devices are here and on the same Wi-Fi now: the first sync straight away
            sync_now(win, st, phone);
            say(win, Some(fill("plenty_sync_paired_with", &[&name])));
        }
        Err(PairProblem::Stopped) => {}
        Err(p) => say(win, Some(problem_words(&p))),
    }
}

fn pair_show(win: &WeatherWindow, phone: &dyn AppPhone) {
    let stop = Arc::new(AtomicBool::new(false));
    if let Some(old) = here(|h| h.pair_stop.replace(stop.clone())) {
        old.store(true, Ordering::Relaxed);
    }
    let weak = win.as_weak();
    let shown = weak.clone();
    phone.pair(
        None,
        Box::new(move |link| {
            later(shown.clone(), move |win, _st, _phone| show_code(win, &link));
        }),
        checker(weak.clone()),
        stop,
        Box::new(move |r| later(weak, move |win, st, phone| paired(win, st, phone, r))),
    );
}

/// The pairing code in the QR dialog.
fn show_code(win: &WeatherWindow, link: &str) {
    if let Some((wd, ht, px)) = plenty_ui::qr::rgba(link, 6) {
        let buf = slint::SharedPixelBuffer::<slint::Rgba8Pixel>::clone_from_slice(&px, wd, ht);
        win.set_qr(slint::Image::from_rgba8(buf));
    }
    win.set_qr_title(w("plenty_sync_pair_title").into());
    win.set_qr_label(w("plenty_sync_qr").into());
    win.set_qr_hint(fill("plenty_sync_qr_hint", &[&w("app_name")]).into());
    win.set_qr_other(SharedString::new());
    win.set_dialog(QR_DIALOG);
}

fn pair_scan(win: &WeatherWindow, phone: &dyn AppPhone, code: String) {
    say(win, Some(w("plenty_sync_connecting")));
    let weak = win.as_weak();
    phone.pair(
        Some(code),
        Box::new(|_| {}),
        checker(weak.clone()),
        Arc::new(AtomicBool::new(false)),
        Box::new(move |r| later(weak, move |win, st, phone| paired(win, st, phone, r))),
    );
}

/// The QR dialog was closed: a pairing code showing can't be used any more. True when one was showing.
pub(crate) fn code_closed() -> bool {
    match here(|h| h.pair_stop.take()) {
        Some(stop) => {
            stop.store(true, Ordering::Relaxed);
            true
        }
        None => false,
    }
}
