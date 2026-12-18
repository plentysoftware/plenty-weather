//! The Radar tab (handover §5.6): BOM's own pictures for the last hour on BOM's layers, the place's dot, pinch to
//! zoom, the range chips under the picture, the timeline with Play and Pause, Which radar?, and the words for off,
//! outside Australia, loading and problems. The pictures are fetched and read away from the screen.

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use slint::{ComponentHandle, ModelRc, SharedString, VecModel};
use weather::time;
use weather_logic::picture::Picture;
use weather_logic::{fill, w};

use crate::{choose, image_of, on, strings, AppPhone, RadarSt, Ui, WeatherWindow};

/// Stops the playback (leaving the tab).
pub(crate) fn stop(st: &mut Ui) {
    st.radar.run = st.radar.run.wrapping_add(1);
    if let Some(p) = st.radar.playback.as_mut() {
        p.pause();
    }
}

fn place_and_radar(
    st: &Ui,
) -> Option<(
    weather::place::Place,
    Result<&'static weather::radar::Radar, weather_logic::radar::NoRadar>,
    i64,
)> {
    let t = st.t();
    let p = t.place()?.clone();
    let r = weather_logic::radar::for_place(&t.settings, t.radar.pick(&p.id), &p);
    let km = r.map_or(t.radar.range(), |r| {
        weather_logic::radar::range_for(r, t.radar.range())
    });
    Some((p, r, km))
}

/// Shows the tab (and starts loading when the view changed).
pub(crate) fn show(win: &WeatherWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let Some((p, r, km)) = place_and_radar(st) else {
        return;
    };
    let r = match r {
        Ok(r) => r,
        Err(no) => {
            let (title, text) = no.words();
            win.set_radar_on(false);
            win.set_radar_off_title(title.into());
            win.set_radar_off_text(text.into());
            return;
        }
    };
    win.set_radar_on(true);
    win.set_radar_line(r.line(km).into());
    let kms: Vec<i64> = r.views.iter().map(|v| v.km).collect();
    win.set_radar_ranges(strings(kms.iter().map(|k| format!("{k} km")).collect()));
    win.set_radar_range(kms.iter().position(|k| *k == km).map_or(0, |i| i as i32));
    match weather_logic::radar::marker(r, km, &p) {
        Some((x, y)) => {
            win.set_radar_x(x as f32);
            win.set_radar_y(y as f32);
            win.set_radar_has_marker(true);
        }
        None => win.set_radar_has_marker(false),
    }
    let key = (p.id.clone(), r.id.clone(), km);
    if st.radar.key.as_ref() != Some(&key) {
        start(win, st, phone, r, km, key);
    }
    show_frame(win, st, phone);
}

fn show_frame(win: &WeatherWindow, st: &Ui, phone: &dyn AppPhone) {
    let s = crate::tabs::shown(st, phone);
    let rs = &st.radar;
    win.set_radar_below(ModelRc::new(VecModel::from(rs.below.clone())));
    win.set_radar_above(ModelRc::new(VecModel::from(rs.above.clone())));
    win.set_radar_count(i32::try_from(rs.frames.len()).unwrap_or(0));
    win.set_radar_status(rs.status.clone().into());
    win.set_radar_problem(rs.problem.clone().into());
    // one lock at a time (taking it again inside froze the app on the Radar tab)
    let name = {
        let t = st.t();
        t.place()
            .and_then(|p| weather_logic::radar::for_place(&t.settings, t.radar.pick(&p.id), p).ok())
            .map(|r| r.name.clone())
            .unwrap_or_default()
    };
    let km = rs.key.as_ref().map_or(0, |k| k.2);
    match (rs.playback.as_ref(), rs.frames.is_empty()) {
        (Some(pb), false) => {
            let at = pb.at.min(rs.frames.len() - 1);
            if let Some((img, when)) = rs.frames.get(at) {
                let t = time::time(*when, &s.tz, s.h24);
                win.set_radar_frame(img.clone());
                win.set_radar_has_frame(true);
                win.set_radar_at(i32::try_from(at).unwrap_or(0));
                win.set_radar_playing(pb.playing);
                win.set_radar_frame_spoken(plenty_ui::frames::spoken(pb, &t).into());
                win.set_radar_spoken(fill("w_radar_spoken", &[&name, &km.to_string(), &t]).into());
                win.set_radar_time(t.into());
            }
        }
        _ => {
            win.set_radar_has_frame(false);
            win.set_radar_time(SharedString::new());
            win.set_radar_spoken(fill("w_radar_spoken", &[&name, &km.to_string(), ""]).into());
        }
    }
}

type Pics = (Vec<(Picture, i64)>, Option<Picture>, Option<Picture>);

fn read(l: &weather_logic::radar::Loaded) -> Pics {
    (
        l.frames
            .iter()
            .filter_map(|(f, p)| weather_logic::radar::frame(p).map(|pic| (pic, f.at)))
            .collect(),
        weather_logic::radar::layers(&l.under),
        weather_logic::radar::layers(&l.over),
    )
}

fn put(st: &mut Ui, pics: Pics) {
    let (frames, under, over) = pics;
    st.radar.frames = frames.iter().map(|(p, at)| (image_of(p), *at)).collect();
    st.radar.below = under.iter().map(image_of).collect();
    st.radar.above = over.iter().map(image_of).collect();
    let n = st.radar.frames.len();
    match st.radar.playback.as_mut() {
        Some(pb) => pb.resize(n),
        None => st.radar.playback = Some(plenty_ui::frames::Playback::new(n)),
    }
}

fn start(
    win: &WeatherWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    r: &'static weather::radar::Radar,
    km: i64,
    key: (String, String, i64),
) {
    let run = st.radar.run.wrapping_add(1);
    st.radar = RadarSt {
        key: Some(key.clone()),
        run,
        status: w("w_radar_loading"),
        loading: true,
        ..RadarSt::default()
    };
    let worker = phone.worker();
    let weak = win.as_weak();
    std::thread::spawn(move || {
        let kept = read(&weather_logic::radar::kept_view(worker.as_ref(), r, km));
        let k1 = key.clone();
        crate::later(weak.clone(), move |win, st, phone| {
            if st.radar.key.as_ref() == Some(&k1) && !kept.0.is_empty() {
                put(st, kept);
                show_frame(win, st, phone);
            }
        });
        let weak2 = weak.clone();
        let k2 = key.clone();
        let loaded = weather_logic::radar::load(worker.as_ref(), r, km, &move |done, total| {
            let k3 = k2.clone();
            crate::later(weak2.clone(), move |win, st, phone| {
                if st.radar.key.as_ref() == Some(&k3) && total > 0 {
                    st.radar.status = weather::radar::loading_words(done, total);
                    show_frame(win, st, phone);
                }
            });
        });
        let result = loaded.map(|l| read(&l));
        crate::later(weak, move |win, st, phone| {
            if st.radar.key.as_ref() != Some(&key) {
                return;
            }
            st.radar.loading = false;
            st.radar.status = String::new();
            match result {
                Ok(pics) if pics.0.is_empty() => {
                    st.radar.problem = weather::check::radar_problem(Some(&r.name), 0)
                        .map(|_| fill("w_radar_no_pictures", &[&r.name]))
                        .unwrap_or_default();
                }
                Ok(pics) => {
                    st.radar.problem = String::new();
                    put(st, pics);
                }
                Err(e) => st.radar.problem = e,
            }
            if win.get_screen() == 0 && st.tab == 3 {
                show_frame(win, st, phone);
            }
        });
    });
}

fn tick(weak: slint::Weak<WeatherWindow>, run: u32, delay: Duration) {
    slint::Timer::single_shot(delay, move || {
        let w2 = weak.clone();
        crate::later(weak, move |win, st, phone| {
            if st.radar.run != run {
                return;
            }
            let Some(pb) = st.radar.playback.as_mut() else {
                return;
            };
            if !pb.playing {
                return;
            }
            pb.step();
            let next = pb.delay();
            show_frame(win, st, phone);
            tick(w2, run, next);
        });
    });
}

pub(crate) fn wire(win: &WeatherWindow, st: &Rc<RefCell<Ui>>, phone: &Rc<dyn AppPhone>) {
    // the problem card's Try again: the radar fetched afresh
    on!(win, st, phone, on_radar_retry, || {
        let mut s = st.borrow_mut();
        s.radar.key = None;
        show(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_radar_play, || {
        let mut s = st.borrow_mut();
        s.radar.run = s.radar.run.wrapping_add(1);
        let run = s.radar.run;
        let delay = s.radar.playback.as_mut().map(|pb| {
            pb.toggle();
            (pb.playing, pb.delay())
        });
        show_frame(&win, &s, phone.as_ref());
        if let Some((true, d)) = delay {
            tick(win.as_weak(), run, d);
        }
    });
    on!(win, st, phone, on_radar_seek, |i| {
        let mut s = st.borrow_mut();
        s.radar.run = s.radar.run.wrapping_add(1);
        if let Some(pb) = s.radar.playback.as_mut() {
            pb.seek(usize::try_from(i).unwrap_or(0));
        }
        show_frame(&win, &s, phone.as_ref());
    });
    on!(win, st, phone, on_radar_range_chosen, |i| {
        let mut s = st.borrow_mut();
        let Some((_, Ok(r), _)) = place_and_radar(&s) else {
            return;
        };
        let Some(km) = r.views.get(usize::try_from(i).unwrap_or(0)).map(|v| v.km) else {
            return;
        };
        {
            let mut t = s.t();
            t.radar.set_range(km);
            let now = phone.now();
            t.settings_changed(now);
            t.save_app();
        }
        show(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_radar_change, || {
        let mut s = st.borrow_mut();
        let Some(p) = s.t().place().cloned() else {
            return;
        };
        let showing = s.t().radar.pick(&p.id).map(str::to_string);
        let options: Vec<(String, String)> = weather_logic::radar::choices(&p, showing.as_deref())
            .into_iter()
            .map(|(id, t, l)| (id, if l.is_empty() { t } else { format!("{t}\n{l}") }))
            .collect();
        choose(
            &win,
            &mut s,
            "radar",
            &w("w_radar_pick_title"),
            &fill("w_radar_pick_text", &[&p.name]),
            options,
            showing.as_deref().unwrap_or(""),
        );
    });
}

/// Which radar? was answered: the pick is kept per place ("" is always the nearest).
pub(crate) fn picked(win: &WeatherWindow, st: &mut Ui, phone: &dyn AppPhone, id: &str) {
    {
        let mut t = st.t();
        let Some(p) = t.place().map(|p| p.id.clone()) else {
            return;
        };
        t.radar.set_pick(&p, Some(id).filter(|i| !i.is_empty()));
        t.save_app();
    }
    show(win, st, phone);
}
