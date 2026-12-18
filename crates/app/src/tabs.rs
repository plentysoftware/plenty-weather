//! The main screen (handover §5.1 to §5.7): the top bar with the place's name, its lines and dots; Today, Hourly,
//! Week and Alerts; fetching the place's weather away from the screen (the first load's card, nothing came, trying
//! again after 20 seconds); swiping sideways between places and pulling down to fetch again.

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use slint::{ComponentHandle, ModelRc, SharedString, VecModel};
use weather_logic::views::{self, Shown};
use weather_logic::{fill, w};

use crate::{
    colour, icon, on, strings, AppPhone, DayRow, Fact, HourCell, HourRow, Tab, TileData, TilePair,
    Ui, WarnRow, WeatherWindow,
};

/// The bottom bar's tabs.
pub const TAB_IDS: [&str; 5] = ["today", "hourly", "week", "radar", "alerts"];

fn dark(st: &Ui) -> bool {
    st.t().shared.choices.theme_mode != plenty_ui::theme::LIGHT
}

fn tone(level: weather::warnings::Level, dark: bool) -> (slint::Color, slint::Color) {
    use plenty_ui::warning::Level as L;
    let l = match level {
        weather::warnings::Level::Severe => L::Severe,
        weather::warnings::Level::Watch => L::Watch,
        weather::warnings::Level::Information => L::Information,
    };
    let (t, on) = l.tone(dark);
    (colour(t), colour(on))
}

/// How the place showing's weather is shown.
pub(crate) fn shown(st: &Ui, phone: &dyn AppPhone) -> Shown {
    let r = st.region(phone);
    let t = st.t();
    views::shown(&t, t.place(), &r, phone.now())
}

/// The place showing's weather from what's kept (the last fetch's problems kept while it's the same place).
pub(crate) fn reload(st: &mut Ui, phone: &dyn AppPhone) {
    let fresh = {
        let t = st.t();
        t.place()
            .and_then(|p| weather_logic::fetch::kept_weather(&t, p, phone.now()))
    };
    let problems = st
        .wx
        .as_ref()
        .filter(|old| fresh.as_ref().is_some_and(|f| f.place_id == old.place_id))
        .map(|old| old.problems.clone())
        .unwrap_or_default();
    st.wx = fresh.map(|mut f| {
        f.problems = problems;
        f
    });
}

fn day_row(d: &views::DayRow, open: bool) -> DayRow {
    DayRow {
        title: d.title.clone().into(),
        picture: icon(d.picture),
        chance: d.chance.clone().into(),
        low: d.low.clone().into(),
        high: d.high.clone().into(),
        from: d.from,
        to: d.to,
        colour: colour(d.colour),
        words: d.words.clone().into(),
        facts: ModelRc::new(VecModel::from(
            d.facts
                .iter()
                .map(|(l, v)| Fact {
                    label: l.clone().into(),
                    value: v.clone().into(),
                })
                .collect::<Vec<_>>(),
        )),
        source: d.source.clone().into(),
        spoken: d.spoken.clone().into(),
        open,
    }
}

fn warn_rows(
    cards: &[views::Card],
    dark: bool,
    open: &std::collections::HashMap<String, String>,
) -> ModelRc<WarnRow> {
    ModelRc::new(VecModel::from(
        cards
            .iter()
            .map(|c| {
                let (t, on) = tone(c.level, dark);
                WarnRow {
                    id: c.id.clone().into(),
                    tag: c.tag.clone().into(),
                    title: c.title.clone().into(),
                    line: c.line.clone().into(),
                    phase: c.phase.clone().into(),
                    spoken: c.spoken.clone().into(),
                    tone: t,
                    on_tone: on,
                    open: open.contains_key(&c.id),
                    text: open.get(&c.id).cloned().unwrap_or_default().into(),
                }
            })
            .collect::<Vec<_>>(),
    ))
}

fn tabs_model() -> ModelRc<Tab> {
    let names = ["w_today", "w_hourly", "w_week", "w_radar", "w_alerts"];
    ModelRc::new(VecModel::from(
        TAB_IDS
            .iter()
            .zip(names)
            .map(|(id, n)| Tab {
                label: w(n).into(),
                icon: icon(id),
                action: false,
            })
            .collect::<Vec<_>>(),
    ))
}

/// Whether the place's clock reads the same as the phone's now.
fn same_clock(place: &jiff::tz::TimeZone, phone_zone: &str, now: i64) -> bool {
    let Ok(t) = jiff::Timestamp::from_millisecond(now) else {
        return true;
    };
    jiff::tz::TimeZone::get(phone_zone)
        .map(|z| z.to_offset(t) == place.to_offset(t))
        .unwrap_or(true)
}

/// Shows the main screen.
pub(crate) fn show(win: &WeatherWindow, st: &mut Ui, phone: &dyn AppPhone) {
    win.set_tabs(tabs_model());
    win.set_tab(i32::try_from(st.tab).unwrap_or(0));
    let s = shown(st, phone);
    let dark = dark(st);
    let updating = {
        let t = st.t();
        t.place().is_some_and(|p| st.fetching.contains(&p.id))
    };
    let (top, has) = {
        let t = st.t();
        (
            views::top(&t, st.wx.as_ref(), &s, updating),
            !t.places.is_empty(),
        )
    };
    win.set_no_swiping(st.t().shared.choices.no_swiping);
    win.set_has_places(has);
    win.set_top_title(top.title.into());
    win.set_top_sub(top.subtitle.into());
    win.set_top_big(top.big.into());
    win.set_top_picture(icon(top.picture));
    win.set_top_strong(top.strong.into());
    win.set_top_plain(top.plain.into());
    win.set_top_small(top.small.into());
    win.set_top_spoken(top.spoken.into());
    win.set_top_dots(strings(top.dots));
    win.set_top_dot(i32::try_from(top.dot).unwrap_or(0));
    win.set_loading(st.loading.is_some() && st.wx.is_none());
    if let Some((n, of)) = st.loading {
        win.set_loading_title(w("w_loading").into());
        // before the asking starts there's nothing to count ("0 of 0" read oddly)
        win.set_loading_line(if of == 0 {
            SharedString::new()
        } else {
            weather::forecast::progress_words(n, of).into()
        });
        // the bar keeps moving until every service has answered: it sat still for 45 s on "2 of 6" (the phone
        // click-through, 18 Dec 2026)
        win.set_loading_moving(n < of || of == 0);
        win.set_loading_done(if of == 0 { 0.0 } else { n as f32 / of as f32 });
    }
    win.set_failed(st.failed.is_some() && st.wx.is_none() && st.loading.is_none());
    if let Some(why) = &st.failed {
        win.set_failed_title(w("w_no_weather_title").into());
        win.set_failed_body(w("w_no_weather").into());
        win.set_failed_why(
            if why.is_empty() {
                String::new()
            } else {
                fill("w_no_weather_why", &[why])
            }
            .into(),
        );
    }
    let place = st.t().place().cloned();
    match st.tab {
        0 => {
            let today = match &st.wx {
                Some(wx) => views::today(&st.t(), wx, &s),
                None => views::Today::default(),
            };
            win.set_today_warnings(warn_rows(&today.warnings, dark, &Default::default()));
            // the hours are the place's own: say so when its clock isn't the phone's (Hobart from Townsville)
            let name = st.t().place().map(|p| p.name.clone()).unwrap_or_default();
            win.set_today_hours_title(
                if name.is_empty() || same_clock(&s.tz, &phone.zone(), s.now) {
                    w("w_next_24")
                } else {
                    format!("{} · {}", w("w_next_24"), fill("wa_place_time", &[&name]))
                }
                .into(),
            );
            win.set_today_words(today.words.unwrap_or_default().into());
            win.set_today_fire(today.fire.unwrap_or_default().into());
            win.set_has_next_hour(today.next_hour.is_some());
            if let Some(n) = today.next_hour {
                win.set_nh_title(n.title.into());
                win.set_nh_bars(ModelRc::new(VecModel::from(n.bars)));
                win.set_nh_labels(strings(n.labels));
                win.set_nh_spoken(n.spoken.into());
            }
            win.set_today_hours(ModelRc::new(VecModel::from(
                today
                    .hours
                    .iter()
                    .map(|h| HourCell {
                        time: h.time.clone().into(),
                        picture: icon(h.picture),
                        temp: h.temp.clone().into(),
                        chance: h.chance.clone().into(),
                        spoken: h.spoken.clone().into(),
                    })
                    .collect::<Vec<_>>(),
            )));
            win.set_today_days(ModelRc::new(VecModel::from(
                today
                    .days
                    .iter()
                    .map(|d| day_row(d, false))
                    .collect::<Vec<_>>(),
            )));
            let tile = |t: &weather::screen::Tile| TileData {
                title: t.title.clone().into(),
                value: t.value.clone().into(),
                fill: t.fill as f32,
                line: t.line.clone().into(),
                spoken: t.spoken().into(),
            };
            let pairs: Vec<TilePair> = today
                .tiles
                .chunks(2)
                .map(|c| {
                    let left = c.first().map(tile);
                    let right = c.get(1).map(tile);
                    TilePair {
                        two: right.is_some(),
                        left: left.unwrap_or_default(),
                        right: right.unwrap_or_default(),
                    }
                })
                .collect();
            win.set_today_tiles(ModelRc::new(VecModel::from(pairs)));
            win.set_today_problems(today.problems.unwrap_or_default().into());
            win.set_today_credits(strings(today.credits));
        }
        1 => {
            let rows = st
                .wx
                .as_ref()
                .map(|wx| views::hourly(wx, &s))
                .unwrap_or_default();
            win.set_hours(ModelRc::new(VecModel::from(
                rows.iter()
                    .map(|h| HourRow {
                        day: h.day.clone().into(),
                        time: h.time.clone().into(),
                        picture: icon(h.picture),
                        temp: h.temp.clone().into(),
                        chance: h.chance.clone().into(),
                        line: h.line.clone().into(),
                        spoken: h.spoken.clone().into(),
                    })
                    .collect::<Vec<_>>(),
            )));
            win.set_chip(i32::try_from(st.chip).unwrap_or(0));
            if let Some(wx) = &st.wx {
                let c = views::chart(wx, &s, st.chip);
                let d = plenty_ui::chart::draw(&c);
                let mark = |m: &[plenty_ui::chart::Mark]| {
                    ModelRc::new(VecModel::from(
                        m.iter()
                            .map(|m| crate::ChartMark {
                                x: m.x,
                                y: m.y,
                                text: m.text.clone().into(),
                            })
                            .collect::<Vec<_>>(),
                    ))
                };
                win.set_chart_units(d.width);
                win.set_chart_line(d.line.clone().into());
                win.set_chart_bars(ModelRc::new(VecModel::from(
                    d.bars
                        .iter()
                        .map(|b| crate::ChartBar {
                            x: b.x,
                            height: b.height,
                        })
                        .collect::<Vec<_>>(),
                )));
                win.set_chart_labels(mark(&d.labels));
                win.set_chart_tags(mark(&d.tags));
                win.set_chart_days(mark(&d.days));
                win.set_chart_spoken(d.spoken.into());
                win.set_chart_name(c.name.clone().into());
                win.set_chart_bar_name(c.bar_name.clone().into());
                let hinted = st.t().own.swipe_hinted;
                win.set_chart_hint(
                    if hinted {
                        String::new()
                    } else {
                        w("w_swipe_48")
                    }
                    .into(),
                );
                if !hinted {
                    let mut t = st.t();
                    t.own.swipe_hinted = true;
                    t.save_app();
                }
            }
        }
        2 => {
            let (rows, foot) = match &st.wx {
                Some(wx) => views::week(&st.t(), wx, &s),
                None => (Vec::new(), None),
            };
            win.set_week_days(ModelRc::new(VecModel::from(
                rows.iter()
                    .enumerate()
                    .map(|(i, d)| day_row(d, st.open_days.contains(&i)))
                    .collect::<Vec<_>>(),
            )));
            win.set_week_foot(foot.unwrap_or_default().into());
        }
        3 => crate::radar::show(win, st, phone),
        _ => {
            let a = match &place {
                Some(p) => views::alerts(&st.t(), p, st.wx.as_ref(), &s),
                None => views::Alerts::default(),
            };
            win.set_alerts_count(a.count.into());
            win.set_alerts(warn_rows(&a.cards, dark, &st.open_warnings));
            let (title, text) = a.empty.unwrap_or_default();
            win.set_alerts_empty_title(title.into());
            win.set_alerts_empty_text(text.into());
            win.set_alerts_summary(a.summary.into());
        }
    }
}

/// Fetches the place showing's weather when it's due (or `pulled`), away from the screen.
pub(crate) fn refresh(win: &WeatherWindow, st: &mut Ui, phone: &dyn AppPhone, pulled: bool) {
    let Some(id) = st.t().place().map(|p| p.id.clone()) else {
        return;
    };
    reload(st, phone);
    let due = weather_logic::fetch::wanted(&st.t(), &id, phone.now(), pulled);
    if !due || st.fetching.contains(&id) {
        show(win, st, phone);
        return;
    }
    st.fetching.insert(id.clone());
    st.failed = None;
    if st.wx.is_none() {
        st.loading = Some((0, 0));
    }
    show(win, st, phone);
    let worker = phone.worker();
    let k = st.k.clone();
    let weak = win.as_weak();
    std::thread::spawn(move || {
        let weak2 = weak.clone();
        let id2 = id.clone();
        let got = weather_logic::fetch::refresh(worker.as_ref(), &k, &id, pulled, &move |n, of| {
            let id3 = id2.clone();
            crate::later(weak2.clone(), move |win, st, phone| {
                if st.loading.is_some() && st.t().place().is_some_and(|p| p.id == id3) {
                    st.loading = Some((n, of));
                    if win.get_screen() == 0 {
                        show(win, st, phone);
                    }
                }
            });
        });
        crate::later(weak, move |win, st, phone| {
            st.fetching.remove(&id);
            let here = st.t().place().is_some_and(|p| p.id == id);
            if here {
                st.loading = None;
                match got {
                    Some(wx) if !wx.is_empty() => {
                        st.wx = Some(wx);
                        st.failed = None;
                    }
                    Some(wx) => {
                        reload(st, phone);
                        if st.wx.is_none() {
                            st.failed = Some(wx.problems.join(", "));
                            retry_later(win, &id);
                        }
                    }
                    None => reload(st, phone),
                }
                if win.get_screen() == 0 {
                    show(win, st, phone);
                }
            }
            phone.widgets_changed();
        });
    });
}

/// Nothing came: one more try by itself after 20 seconds.
fn retry_later(win: &WeatherWindow, id: &str) {
    let weak = win.as_weak();
    let id = id.to_string();
    slint::Timer::single_shot(
        Duration::from_millis(weather::forecast::RETRY_MS as u64),
        move || {
            crate::later(weak, move |win, st, phone| {
                let still = st.failed.is_some() && st.t().place().is_some_and(|p| p.id == id);
                if still {
                    refresh(win, st, phone, true);
                }
            });
        },
    );
}

/// Shows another place (swiping, the dots, Your places).
pub(crate) fn go_to(win: &WeatherWindow, st: &mut Ui, phone: &dyn AppPhone, i: usize) {
    {
        let mut t = st.t();
        t.show(i);
        t.save_app();
    }
    st.wx = None;
    st.failed = None;
    st.loading = None;
    st.open_warnings.clear();
    st.open_days = [0].into_iter().collect();
    refresh(win, st, phone, false);
}

/// Opens or closes a warning's full words on Alerts (fetched from BOM once, as plain words).
pub(crate) fn read_warning(
    win: &WeatherWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    id: &str,
    open: bool,
) {
    if !open {
        st.open_warnings.remove(id);
        show(win, st, phone);
        return;
    }
    if st.open_warnings.get(id).is_some_and(|t| !t.is_empty()) {
        return;
    }
    st.open_warnings.insert(id.to_string(), String::new());
    let worker = phone.worker();
    let weak = win.as_weak();
    let id = id.to_string();
    std::thread::spawn(move || {
        let text = worker
            .fetch(&weather::bom::warning_url(&id))
            .ok()
            .and_then(|t| weather::bom::parse_warning_text(&t));
        let words = weather::warnings::full_text_or_problem(text);
        crate::later(weak, move |win, st, phone| {
            if let Some(t) = st.open_warnings.get_mut(&id) {
                *t = words;
                if win.get_screen() == 0 {
                    show(win, st, phone);
                }
            }
        });
    });
}

pub(crate) fn wire(win: &WeatherWindow, st: &Rc<RefCell<Ui>>, phone: &Rc<dyn AppPhone>) {
    on!(win, st, phone, on_tab_chosen, |i| {
        let mut s = st.borrow_mut();
        s.tab = usize::try_from(i).unwrap_or(0).min(4);
        if s.tab != 3 {
            crate::radar::stop(&mut s);
        }
        show(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_open_settings, || {
        let mut s = st.borrow_mut();
        crate::settings::open(&win, &mut s, phone.as_ref(), None);
    });
    on!(win, st, phone, on_switch_tapped, || {
        let mut s = st.borrow_mut();
        crate::places::open_picker(&win, &mut s, phone.as_ref(), false);
    });
    on!(win, st, phone, on_dot_chosen, |i| {
        let mut s = st.borrow_mut();
        go_to(
            &win,
            &mut s,
            phone.as_ref(),
            usize::try_from(i).unwrap_or(0),
        );
    });
    on!(win, st, phone, on_swiped, |by| {
        let mut s = st.borrow_mut();
        let (n, at) = {
            let t = s.t();
            (t.places.len(), t.showing())
        };
        if n < 2 {
            return;
        }
        let next = if by > 0 {
            (at + 1) % n
        } else {
            (at + n - 1) % n
        };
        go_to(&win, &mut s, phone.as_ref(), next);
    });
    on!(win, st, phone, on_pulled, || {
        let mut s = st.borrow_mut();
        refresh(&win, &mut s, phone.as_ref(), true);
    });
    on!(win, st, phone, on_empty_add, || {
        let mut s = st.borrow_mut();
        crate::places::open_picker(&win, &mut s, phone.as_ref(), true);
    });
    on!(win, st, phone, on_empty_location_tapped, || {
        let mut s = st.borrow_mut();
        crate::places::use_location(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_try_again, || {
        let mut s = st.borrow_mut();
        refresh(&win, &mut s, phone.as_ref(), true);
    });
    on!(win, st, phone, on_check_tapped, || {
        let mut s = st.borrow_mut();
        crate::settings::open_check(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_problems_tapped, || {
        let mut s = st.borrow_mut();
        crate::settings::open_check(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_warning_tapped, |id| {
        let mut s = st.borrow_mut();
        s.tab = 4;
        read_warning(&win, &mut s, phone.as_ref(), &id, true);
        show(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_chip_chosen, |i| {
        let mut s = st.borrow_mut();
        s.chip = usize::try_from(i).unwrap_or(0).min(4);
        show(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_day_tapped, |i| {
        let mut s = st.borrow_mut();
        let i = usize::try_from(i).unwrap_or(0);
        if !s.open_days.remove(&i) {
            s.open_days.insert(i);
        }
        show(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_alert_read, |id| {
        let mut s = st.borrow_mut();
        let open = !s.open_warnings.contains_key(id.as_str());
        read_warning(&win, &mut s, phone.as_ref(), &id, open);
        show(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_notify_change, || {
        let mut s = st.borrow_mut();
        crate::settings::open(
            &win,
            &mut s,
            phone.as_ref(),
            Some(plenty_ui::settings::ids::NOTIFICATIONS),
        );
    });
}
