//! The home-screen widgets (0.20.4's `WeatherWidget`, drawn by plenty-shell from Weather's two layouts with what
//! these say), each with its own place, look and background (0.20.4's choices carried across exactly; new widgets
//! follow Widget style), the Weather widgets page's list, and the shortcuts' and tile's places.
//!
//! - **Now only** (`weather_widget`): the picture, the temperature, the place, and "Partly cloudy · 24° / 34°"
//!   (with "5 min ago" when Show when it was updated is on).
//! - **Now and the next 5 days** (`weather_widget_forecast`): the same, then five days, each its name, picture and
//!   "34°/24°".
//!
//! Tapping a widget opens Weather at its place.

use plenty_shell::widget::{Backdrop, WidgetView};
use weather::model::Condition;
use weather::place::{Place, MINE};
use weather::settings::WidgetPrefs;
use weather::time;

use crate::keep::Kept;
use crate::views;
use crate::{fill, w};

/// The widget's provider: 0.20.4's class name (a one-line stub of plenty-shell's `PlentyWidget`).
pub const PROVIDER: &str = "org.plentysoftware.weather.WeatherWidget";
/// The tile's place: the Radar tab.
pub const RADAR: &str = "radar";
/// The Add a place shortcut's place.
pub const ADD_PLACE: &str = "add_place";

/// The place a widget shows: its own pick, else the first place.
pub fn place_for(k: &Kept, id: i64) -> Option<&Place> {
    let pick = k.widgets.get(&id).map_or("first", |w| w.place.as_str());
    match pick {
        "first" => k.places.first(),
        MINE => k.places.iter().find(|p| p.mine).or(k.places.first()),
        other => k.places.iter().find(|p| p.id == other).or(k.places.first()),
    }
}

/// A widget's choices (a new widget gets Follow Widget style).
pub fn prefs(k: &mut Kept, id: i64) -> WidgetPrefs {
    k.widgets
        .entry(id)
        .or_insert_with(WidgetPrefs::new_widget)
        .clone()
}

/// The background a widget is drawn on.
pub fn backdrop(k: &Kept, background: &str) -> Backdrop {
    let bar = k.shared.choices.bar.unwrap_or(crate::BAR);
    match background {
        "style" => match k.shared.choices.widget_style {
            1 => Backdrop::Light,
            2 => Backdrop::Dark,
            _ => Backdrop::App(bar),
        },
        other => Backdrop::from_word(other, bar),
    }
}

/// What widget `id` shows.
pub fn view(k: &mut Kept, id: i64, region: &plenty_ui::region::Region, now: i64) -> WidgetView {
    let wp = prefs(k, id);
    let forecast = wp.style == "forecast";
    let layout = if forecast {
        "weather_widget_forecast"
    } else {
        "weather_widget"
    };
    let bd = backdrop(k, &wp.background);
    let ink = bd.text();
    let place = place_for(k, id).cloned();
    let wx = place
        .as_ref()
        .and_then(|p| crate::fetch::kept_weather(k, p, now));
    let mut v = WidgetView::new(layout)
        .backdrop("widget_root", bd)
        .text_colour("widget_temp", ink)
        .text_colour("widget_place", ink)
        .text_colour("widget_line", ink);
    let open = place
        .as_ref()
        .map_or_else(|| "today".to_string(), |p| format!("today:{}", p.id));
    v = v.open("widget_root", &open);
    let (Some(p), Some(wx)) = (place.as_ref(), wx.as_ref()) else {
        v = v
            .text("widget_temp", &w("w_no_value"))
            .text(
                "widget_place",
                &place
                    .as_ref()
                    .map_or_else(|| w("w_app_title"), |p| p.name.clone()),
            )
            .text(
                "widget_line",
                &w(if place.is_none() {
                    "w_widget_empty"
                } else {
                    "w_widget_waiting"
                }),
            )
            .image("widget_icon", "wx_cloud");
        if forecast {
            v = v.shown("widget_days", false);
        }
        return v;
    };
    let s = views::shown(k, Some(p), region, now);
    let d = wx.days.first();
    let n = wx.now.as_ref();
    let code = n
        .map(|n| n.code)
        .filter(|c| *c != Condition::Unknown)
        .or(d.map(|d| d.code))
        .unwrap_or_default();
    let night = n.is_some_and(|n| n.is_night);
    let mut parts = vec![code.words(night)];
    if let Some(d) = d {
        parts.push(format!(
            "{} / {}",
            s.units.temp(d.min_c),
            s.units.temp(d.max_c)
        ));
    }
    if wp.updated {
        parts.push(time::ago(weather::screen::updated_at(wx), now));
    }
    let temp = s
        .units
        .temp(n.and_then(|n| n.temp_c).or(d.and_then(|d| d.max_c)));
    v = v
        .text("widget_temp", &temp)
        .text("widget_place", &p.name)
        .text("widget_line", &parts.join(" · "))
        .image("widget_icon", views::picture(code, night))
        .spoken(
            "widget_root",
            &format!("{}: {temp}, {}", p.name, parts.join(", ")),
        );
    if forecast {
        v = v.shown("widget_days", true);
        for i in 1..=5 {
            let day = wx.days.get(i);
            let name = day
                .map(|d| time::weekday(d.date, &s.tz, false))
                .unwrap_or_default();
            let short = name.split(' ').next().unwrap_or_default().to_string();
            v = v
                .text(&format!("widget_d{i}"), &short)
                .text_colour(&format!("widget_d{i}"), ink)
                .text_colour(&format!("widget_d{i}_temp"), ink)
                .text(
                    &format!("widget_d{i}_temp"),
                    &day.map(|d| {
                        format!(
                            "{}°/{}°",
                            s.units.temp_number(d.max_c),
                            s.units.temp_number(d.min_c)
                        )
                    })
                    .unwrap_or_default(),
                )
                .image(
                    &format!("widget_d{i}_icon"),
                    views::picture(day.map_or(Condition::Unknown, |d| d.code), false),
                );
        }
    }
    v
}

/// Changes one of a widget's choices: `place`, `style`, `bg` or `updated`.
pub fn set(k: &mut Kept, id: i64, what: &str, value: &str) {
    let mut wp = prefs(k, id);
    match what {
        "place" => wp.place = value.to_string(),
        "style" if ["compact", "forecast"].contains(&value) => wp.style = value.to_string(),
        "bg" if ["style", "app", "dark", "light", "clear"].contains(&value) => {
            wp.background = value.to_string();
        }
        "updated" => wp.updated = value == "true",
        _ => return,
    }
    k.widgets.insert(id, wp);
    k.save_app();
}

/// Forgets widgets no longer on the home screen (when the phone can say which are).
pub fn tidy(k: &mut Kept, on_screen: &[i32]) {
    if on_screen.is_empty() {
        return;
    }
    let before = k.widgets.len();
    k.widgets
        .retain(|id, _| on_screen.iter().any(|s| i64::from(*s) == *id));
    for id in on_screen {
        k.widgets
            .entry(i64::from(*id))
            .or_insert_with(WidgetPrefs::new_widget);
    }
    if before != k.widgets.len() {
        k.save_app();
    }
}

/// The Weather widgets page's rows: (id, "Widget 1", "Bohle Plains · 5 days").
pub fn rows(k: &Kept) -> Vec<(i64, String, String)> {
    k.widgets
        .iter()
        .enumerate()
        .map(|(i, (id, wp))| {
            let name = place_for(k, *id).map_or_else(|| w("w_app_title"), |p| p.name.clone());
            let line = fill(
                if wp.style == "forecast" {
                    "wa_widget_days"
                } else {
                    "wa_widget_now"
                },
                &[&name],
            );
            (*id, fill("w_widget_n", &[&(i + 1).to_string()]), line)
        })
        .collect()
}

/// The icon's shortcuts (hold the icon): Radar, Alerts, Add a place; each opens at the place showing.
pub fn shortcuts() -> Vec<(String, String, String, String)> {
    vec![
        (
            "radar".into(),
            w("w_radar"),
            "wx_tab_radar".into(),
            RADAR.into(),
        ),
        (
            "alerts".into(),
            w("w_alerts"),
            "wx_tab_alerts".into(),
            "alerts".into(),
        ),
        (
            "add_place".into(),
            w("w_add_place"),
            "wx_add".into(),
            ADD_PLACE.into(),
        ),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fake::{vector, MONDAY};
    use weather::forecast::Raw;

    #[test]
    fn widgets_keep_their_choices_and_draw() {
        let d = tempfile::tempdir().unwrap();
        let mut k = Kept::open(Some(d.path()), MONDAY);
        let r = plenty_ui::region::Region::new(Default::default(), "AU", None, Some(false));
        let empty = view(&mut k, 7, &r, MONDAY).encode().join("|");
        assert!(empty.contains("Open Weather to add a place"));
        assert_eq!(
            k.widgets.get(&7).map(|w| w.background.as_str()),
            Some("style")
        );
        k.places
            .push(Place::new("l", "London", "England", 51.5, -0.12));
        k.keep_raw(
            "l",
            &Raw {
                om: Some(vector("om-forecast-london.json")),
                fetched_at: MONDAY,
                ..Raw::default()
            },
        );
        set(&mut k, 7, "style", "forecast");
        set(&mut k, 7, "bg", "clear");
        let v = view(&mut k, 7, &r, MONDAY).encode();
        assert_eq!(v[0], "weather_widget_forecast");
        assert!(v.join("|").contains("London"));
        assert_eq!(backdrop(&k, "clear"), Backdrop::SeeThrough);
        k.shared.choices.widget_style = 2;
        assert_eq!(backdrop(&k, "style"), Backdrop::Dark);
        assert_eq!(rows(&k)[0].1, "Widget 1");
        assert!(rows(&k)[0].2.contains("5 days"));
        tidy(&mut k, &[8]);
        assert!(k.widgets.contains_key(&8) && !k.widgets.contains_key(&7));
        assert_eq!(shortcuts().len(), 3);
    }
}
