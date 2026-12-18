//! Weather's own Settings pages (handover §7.2, §7.3, §7.6) and what Plenty Core's shared pages need from Weather:
//! the main page in its fixed order with **Weather** (Places · Weather sources · Weather units · Today screen ·
//! Connection check), Notifications, Permissions, Make it yours with Widgets first, Privacy with Share today's
//! forecast and Going online, About with the sources' credits.

use plenty_ui::settings::{make, App, Need, NeedGroup, Page, Row, Section, Value};
use serde_json::Value as Json;
use weather::settings::{self as rules, Settings, BOM, OFF, OM};
use weather::sync::SendKind;

use crate::keep::Kept;
use crate::{fill, w};

/// Places (opens Weather's own Places screen).
pub const PLACES: &str = "w_places";
/// Weather sources.
pub const SOURCES: &str = "w_sources";
/// Weather units.
pub const UNITS: &str = "w_units";
/// Today screen.
pub const TILES: &str = "w_tiles";
/// Weather widgets.
pub const WIDGETS: &str = "w_widgets";
/// Set up the widget.
pub const WIDGET_SETUP: &str = "w_widget_setup";

/// The tile switches' keys, in Today screen's order (each `tile_<id>`).
pub const TILE_KEYS: [&str; 12] = [
    "tile_wind",
    "tile_rain",
    "tile_air",
    "tile_humidity",
    "tile_uv",
    "tile_visibility",
    "tile_pressure",
    "tile_feels",
    "tile_sun",
    "tile_moon",
    "tile_fire",
    "tile_pollen",
];

fn row_opens(title: &str, icon: &'static str, page: &str) -> Row {
    make::opens(title, icon, page)
}

/// What Settings' main page holds (Plenty Core builds it in the fixed order).
pub fn app(widget_count: usize) -> App {
    App {
        name: w("app_name"),
        description: w("w_settings_line"),
        connect: true,
        other_sync: true,
        backups: true,
        bin: true,
        own: vec![make::section(
            Some(&w("w_section_weather")),
            vec![
                row_opens(&w("w_places"), "place", PLACES),
                row_opens(&w("w_sources"), "sources", SOURCES),
                row_opens(&w("w_units"), "units", UNITS),
                row_opens(&w("w_today_screen"), "tiles", TILES),
                Row::Action {
                    title: w("w_connection_check"),
                    info: None,
                    id: "w_check",
                    value: None,
                    danger: false,
                    icon: Some("check"),
                },
            ],
        )],
        notifications: true,
        permissions: true,
        advanced: false,
        help_page: Some("https://github.com/plentysoftware/plenty-weather#help".into()),
        version: crate::VERSION.into(),
        home_assistant: false,
        widgets: vec![
            Row::Page {
                title: w("w_widgets"),
                icon: "widget",
                page: WIDGETS.into(),
                summary: Some(crate::count(
                    "wa_widgets_on",
                    i64::try_from(widget_count).unwrap_or(0),
                )),
            },
            make::action(
                &w("wa_add_tile"),
                Some(&w("wa_add_tile_info")),
                "w_add_tile",
                None,
                false,
            ),
        ],
        bottom_bar: true,
        // Weather's export takes a password; it doesn't carry the Plenty Connect details (STATUS, 15 Dec)
        export: plenty_ui::settings::Export {
            password: true,
            connect: false,
        },
    }
}

/// What About thanks: the sources first, then each crate and project.
pub fn credits() -> Vec<String> {
    let mut v: Vec<String> = [
        "w_credit_bom",
        "w_credit_open_meteo",
        "w_credit_osm_about",
        "w_credit_socket_about",
    ]
    .iter()
    .map(|k| w(k))
    .collect();
    v.extend(
        [
            "Slint",
            "jiff",
            "serde_json",
            "png",
            "ureq",
            "rustls",
            "zip",
            "zxing-android-embedded",
        ]
        .iter()
        .map(|s| (*s).to_string()),
    );
    v
}

/// What the phone allows, for Notifications and Permissions.
#[derive(Debug, Clone, Copy, Default)]
pub struct Allowed {
    /// Notifications.
    pub notifications: bool,
    /// Rough location.
    pub location: bool,
    /// Do Not Disturb access.
    pub dnd: bool,
    /// Battery not restricted.
    pub battery: bool,
    /// Format says metric.
    pub metric: bool,
    /// 24-hour times.
    pub h24: bool,
}

fn to_ui(v: &Json) -> Value {
    match v {
        Json::Bool(b) => Value::Bool(*b),
        Json::Number(n) => Value::Int(n.as_i64().unwrap_or(0)),
        Json::String(s) => Value::Text(s.clone()),
        _ => Value::Text(String::new()),
    }
}

fn static_key(key: &str) -> &'static str {
    rules::find(key).map_or("", |s| s.key)
}

fn choice(s: &Settings, key: &str, title: &str, info: Option<&str>, a: Allowed) -> Row {
    let options = rules::choices(key, a.metric, a.h24)
        .iter()
        .map(|(v, n)| (to_ui(v), n.clone()))
        .collect();
    make::choice(
        &w(title),
        info.map(w).as_deref(),
        static_key(key),
        options,
        s.get(key).map_or(Value::Text(String::new()), |v| to_ui(&v)),
    )
}

fn toggle(s: &Settings, key: &str, title: &str, info: Option<&str>) -> Row {
    make::toggle(
        &w(title),
        info.map(w).as_deref(),
        static_key(key),
        s.bool(key),
        None,
    )
}

/// One of Weather's own pages, or a shared page Weather fills (Notifications, Permissions).
pub fn page(k: &Kept, id: &str, a: Allowed) -> Option<Page> {
    let s = &k.settings;
    match id {
        SOURCES => {
            let mut om = vec![choice(s, "om_mode", "w_om_mode", Some("w_om_mode_info"), a)];
            match s.text("om_mode").as_str() {
                "key" => om.push(make::action(
                    &w("w_om_key"),
                    Some(&w("w_om_key_info")),
                    "w_om_key",
                    Some(&rules::key_value(&s.text("om_key"))),
                    false,
                )),
                "own" => om.push(make::action(
                    &w("w_om_server"),
                    Some(&w("w_om_server_info")),
                    "w_om_server",
                    Some(&rules::server_value(&s.text("om_server"))),
                    false,
                )),
                _ => {}
            }
            Some(make::page(
                SOURCES,
                &w("w_sources"),
                &w("w_sources_desc"),
                vec![
                    make::section(
                        Some(&w("w_section_forecasts")),
                        vec![
                            choice(
                                s,
                                "src_forecast",
                                "w_src_forecast",
                                Some("w_src_forecast_info"),
                                a,
                            ),
                            choice(s, "om_model", "w_src_model", Some("w_src_model_info"), a),
                        ],
                    ),
                    make::section(
                        Some(&w("w_section_now")),
                        vec![choice(s, "src_now", "w_src_now", Some("w_src_now_info"), a)],
                    ),
                    make::section(
                        Some(&w("w_section_maps")),
                        vec![
                            choice(s, "src_radar", "w_src_radar", Some("w_src_radar_info"), a),
                            choice(
                                s,
                                "src_warnings",
                                "w_src_warnings",
                                Some("w_src_warnings_info"),
                                a,
                            ),
                        ],
                    ),
                    make::section(
                        Some(&w("w_section_extras")),
                        vec![choice(s, "src_air", "w_src_air", Some("w_src_air_info"), a)],
                    ),
                    make::section(Some(&w("w_section_open_meteo")), om),
                    make::section(None, vec![make::note(&w("w_sources_note"))]),
                ],
            ))
        }
        UNITS => Some(make::page(
            UNITS,
            &w("w_units"),
            &w("w_units_desc"),
            vec![
                make::section(
                    None,
                    vec![
                        choice(s, "unit_wind", "w_unit_wind", None, a),
                        choice(s, "unit_pressure", "w_unit_pressure", None, a),
                    ],
                ),
                make::section(
                    Some(&w("w_section_from_format")),
                    vec![
                        make::note(&w("w_units_note")),
                        Row::Page {
                            title: w("w_open_format"),
                            icon: "format",
                            page: plenty_ui::settings::ids::FORMAT.into(),
                            summary: None,
                        },
                    ],
                ),
            ],
        )),
        TILES => {
            let on = s.tiles();
            let rows = rules::TILES
                .iter()
                .zip(TILE_KEYS)
                .map(|(t, key)| {
                    let info = match *t {
                        "fire" => Some(w("w_tile_fire_info")),
                        "pollen" => Some(w("w_tile_pollen_info")),
                        _ => None,
                    };
                    make::toggle(
                        &rules::tile_name(t),
                        info.as_deref(),
                        key,
                        on.contains(t),
                        None,
                    )
                })
                .collect();
            Some(make::page(
                TILES,
                &w("w_today_screen"),
                &w("w_tiles_desc"),
                vec![make::section(Some(&w("w_section_tiles")), rows)],
            ))
        }
        WIDGETS => {
            let list = crate::widgets::rows(k);
            let mut yours: Vec<Row> = if list.is_empty() {
                vec![make::note(&w("w_widgets_none"))]
            } else {
                list.iter()
                    .map(|(_, name, line)| {
                        make::action(name, None, "w_widget_row", Some(line), false)
                    })
                    .collect()
            };
            yours.push(make::action(
                &w("w_widget_add"),
                Some(&w("w_widget_add_info")),
                "w_widget_add",
                None,
                false,
            ));
            Some(make::page(
                WIDGETS,
                &w("w_widgets"),
                &w("w_widgets_desc"),
                vec![
                    make::section(Some(&w("w_section_your_widgets")), yours),
                    make::section(
                        Some(&w("w_section_widget_updates")),
                        vec![
                            choice(
                                s,
                                "widget_every",
                                "w_widget_every",
                                Some("w_widget_every_info"),
                                a,
                            ),
                            make::action(
                                &w("w_widget_update_now"),
                                None,
                                "w_widget_now",
                                None,
                                false,
                            ),
                        ],
                    ),
                    make::section(None, vec![make::note(&w("wa_widgets_note"))]),
                ],
            ))
        }
        plenty_ui::settings::ids::NOTIFICATIONS => {
            let mut warn = vec![toggle(
                s,
                "n_warnings",
                "w_n_warnings",
                Some("w_n_warnings_info"),
            )];
            if s.bool("n_warnings") {
                warn.push(toggle(s, "n_urgent", "w_n_urgent", Some("w_n_urgent_info")));
                warn.push(choice(s, "n_places", "w_n_places", None, a));
            }
            warn.push(choice(s, "n_every", "w_n_every", Some("w_n_every_info"), a));
            let mut p = plenty_ui::settings::notifications(
                vec![
                    make::section(Some(&w("w_section_warnings")), warn),
                    make::section(
                        Some(&w("w_section_rain")),
                        vec![
                            toggle(s, "n_rain", "w_n_rain", Some("w_n_rain_info")),
                            choice(s, "n_daily", "w_n_daily", Some("w_n_daily_info"), a),
                        ],
                    ),
                ],
                true,
            );
            p.description = w("w_notify_desc");
            Some(p)
        }
        plenty_ui::settings::ids::PERMISSIONS => Some(plenty_ui::settings::permissions_grouped(
            &[NeedGroup {
                label: String::new(),
                needs: vec![
                    Need {
                        id: "location",
                        title: w("wa_perm_location"),
                        why: w("w_perm_location_info"),
                        allowed: a.location,
                    },
                    Need {
                        id: "notifications",
                        title: w("wa_perm_notifications"),
                        why: w("w_perm_notifications_info"),
                        allowed: a.notifications,
                    },
                    Need {
                        id: "dnd",
                        title: w("w_perm_dnd"),
                        why: w("w_perm_dnd_info"),
                        allowed: a.dnd,
                    },
                    Need {
                        id: "battery",
                        title: w("wa_perm_battery"),
                        why: w("w_perm_battery_info"),
                        allowed: a.battery,
                    },
                    Need {
                        id: "internet",
                        title: w("w_perm_internet"),
                        why: w("w_perm_internet_info"),
                        allowed: true,
                    },
                ],
            }],
            None,
        )),
        _ => None,
    }
}

/// Set up the widget (opened as a widget is added, and from Weather widgets).
pub fn widget_setup(k: &Kept, id: i64) -> Page {
    let wp = k
        .widgets
        .get(&id)
        .cloned()
        .unwrap_or_else(rules::WidgetPrefs::new_widget);
    let mut places = vec![(Value::Text("first".into()), w("w_widget_first_place"))];
    if k.places.iter().any(|p| p.mine) {
        places.push((Value::Text("mine".into()), w("w_my_location")));
    }
    places.extend(
        k.places
            .iter()
            .filter(|p| !p.mine)
            .map(|p| (Value::Text(p.id.clone()), p.name.clone())),
    );
    let t = |v: &str| Value::Text(v.into());
    make::page(
        WIDGET_SETUP,
        &w("w_widget_setup"),
        &w("w_widget_setup_desc"),
        vec![make::section(
            None,
            vec![
                make::choice(
                    &w("w_widget_place"),
                    Some(&w("w_widget_place_info")),
                    "wset_place",
                    places,
                    t(&wp.place),
                ),
                make::choice(
                    &w("w_widget_style"),
                    None,
                    "wset_style",
                    vec![
                        (t("compact"), w("w_widget_compact")),
                        (t("forecast"), w("w_widget_forecast")),
                    ],
                    t(&wp.style),
                ),
                make::choice(
                    &w("w_widget_background"),
                    Some(&w("w_widget_background_info")),
                    "wset_bg",
                    vec![
                        (t("style"), w("w_widget_bg_style")),
                        (t("app"), w("w_widget_bg_app")),
                        (t("dark"), w("w_widget_bg_dark")),
                        (t("light"), w("w_widget_bg_light")),
                        (t("clear"), w("w_widget_bg_clear")),
                    ],
                    t(&wp.background),
                ),
                make::toggle(
                    &w("w_widget_updated"),
                    Some(&w("w_widget_updated_info")),
                    "wset_updated",
                    wp.updated,
                    None,
                ),
            ],
        )],
    )
}

/// Going online (Privacy and security): every service Weather reaches, each with what it's for.
pub fn online(k: &Kept) -> Vec<Row> {
    let s = &k.settings;
    let bom_on = s.text("src_forecast") == BOM
        || s.text("src_now") == BOM
        || s.text("src_radar") == BOM
        || s.text("src_warnings") == BOM;
    vec![
        // what each is for, shown under its switch (a switch's ⓘ words aren't shown on the page)
        make::toggle(
            &w("wa_online_bom"),
            Some(&w("wa_online_bom_info")),
            "online_bom",
            bom_on,
            Some(&w("wa_online_bom_info")),
        ),
        plenty_ui::settings::always_on(&w("wa_online_om"), &w("wa_online_om_info")),
        make::toggle(
            &w("wa_online_osm"),
            Some(&w("wa_online_osm_info")),
            "online_osm",
            !k.own.osm_off,
            Some(&w("wa_online_osm_info")),
        ),
    ]
}

/// Privacy and security: Plenty Core's page (App lock, Hide from screenshots, Going online), then **Other Plenty
/// apps** (Share today's forecast).
pub fn privacy(k: &Kept) -> Page {
    privacy_on(
        k,
        plenty_ui::settings::privacy(
            k.lock.on,
            k.lock.after_ms,
            k.shared.hide_screens,
            &online(k),
        ),
    )
}

/// Weather's Other Plenty apps section added to Plenty Core's Privacy and security page, which already holds the
/// privacy round's rows Weather turns on ([`pieces`]).
pub fn privacy_on(k: &Kept, mut p: Page) -> Page {
    p.sections.push(Section {
        label: Some(w("w_section_other_apps")),
        rows: vec![toggle(
            &k.settings,
            "share_today",
            "w_share_today",
            Some("w_share_today_info"),
        )],
    });
    p
}

/// The privacy round's pieces Weather turns on (Plenty Core's docs/PRIVACY-ROUND.md): a rough location for the
/// weather services, offline mode, a proxy or Tor for them, and What this app sent. Weather shares no files or
/// pictures and copies nothing sensitive, so not Share privately, plain names or the clipboard.
pub fn pieces() -> plenty_ui::privacy::Pieces {
    plenty_ui::privacy::Pieces {
        rough_location: true,
        offline: true,
        proxy: true,
        sent: true,
        ..Default::default()
    }
}

/// What this app sends, for Plenty Connect's page: (kind, words, on).
pub fn kinds(k: &Kept) -> Vec<(String, String, bool)> {
    SendKind::ALL
        .iter()
        .map(|sk| (sk.key().to_string(), sk.words(), k.own.sends.is_on(*sk)))
        .collect()
}

/// What never leaves this phone, for the Stays on this phone note.
pub fn stays_here() -> Vec<String> {
    rules::STAYS_PARTS.iter().map(|(key, _)| w(key)).collect()
}

/// What changed when a setting is set from a page.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Set {
    /// It was one of Weather's.
    pub own: bool,
    /// Every place's weather is fetched again.
    pub refetch: bool,
    /// The background work is set again.
    pub reschedule: bool,
    /// The notification channels are made again.
    pub channels: bool,
}

fn json_of(v: &Value) -> Json {
    match v {
        Value::Bool(b) => Json::Bool(*b),
        Value::Int(i) => Json::from(*i),
        Value::Text(s) => Json::String(s.clone()),
    }
}

/// Sets one of Weather's own settings from a page (a tile switch, Going online's switches too).
pub fn set(k: &mut Kept, key: &str, v: &Value, now: i64) -> Set {
    let mut out = Set::default();
    if let Some(i) = TILE_KEYS.iter().position(|t| *t == key) {
        let id = rules::TILES.get(i).copied().unwrap_or_default();
        let mut on: Vec<&str> = k.settings.tiles();
        let want = matches!(v, Value::Bool(true));
        on.retain(|t| *t != id);
        if want {
            on.push(id);
        }
        let ordered: Vec<&str> = rules::TILES
            .iter()
            .copied()
            .filter(|t| on.contains(t))
            .collect();
        let _ = k.settings.set("tiles", &Json::String(ordered.join(",")));
        out.own = true;
    } else if key == "online_bom" {
        let on = matches!(v, Value::Bool(true));
        let (f, r) = if on { (BOM, BOM) } else { (OM, OFF) };
        for (key, val) in [
            ("src_forecast", f),
            ("src_now", f),
            ("src_radar", r),
            ("src_warnings", r),
        ] {
            let _ = k.settings.set(key, &Json::String(val.into()));
        }
        out = Set {
            own: true,
            refetch: true,
            reschedule: true,
            channels: false,
        };
    } else if key == "online_osm" {
        k.own.osm_off = !matches!(v, Value::Bool(true));
        k.save_app();
        out.own = true;
        return out;
    } else if rules::find(key).is_some() && !rules::is_phone_only(key) && key != "om_key" {
        if k.settings.set(key, &json_of(v)).is_err() {
            return out;
        }
        out.own = true;
        out.refetch = rules::REFETCH_KEYS.contains(&key);
        out.reschedule = key.starts_with("n_") || key == "widget_every";
        out.channels = key == "n_urgent";
    } else {
        return out;
    }
    if out.refetch {
        k.mark_all_stale();
    }
    k.settings_changed(now);
    k.save_app();
    out
}

/// "2 on your home screen" for the Weather widgets row.
pub fn widgets_summary(n: usize) -> String {
    fill("wa_widgets_on#other", &[&n.to_string()])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rows(p: &Page) -> Vec<String> {
        p.sections
            .iter()
            .flat_map(|s| &s.rows)
            .map(|r| r.title().to_string())
            .collect()
    }

    #[test]
    fn the_main_page_in_its_fixed_order() {
        let main = plenty_ui::settings::main(&app(2));
        let titles = rows(&main);
        let at = |t: &str| titles.iter().position(|x| x == t).unwrap_or(usize::MAX);
        assert!(at("Plenty Connect") < at("Your data"));
        assert!(at("Backups") < at("Places"));
        assert!(at("Places") < at("Weather sources"));
        assert!(at("Connection check") < at("Notifications"));
        assert!(at("Notifications") < at("Permissions"));
        assert!(at("About") < usize::MAX);
    }

    #[test]
    fn own_pages_and_their_settings() {
        let mut k = Kept::default();
        let a = Allowed {
            metric: true,
            ..Allowed::default()
        };
        let src = page(&k, SOURCES, a).unwrap();
        assert!(rows(&src)
            .iter()
            .any(|r| r == "Forecast and written outlook"));
        assert!(!rows(&src).iter().any(|r| r == "API key"));
        assert!(set(&mut k, "om_mode", &Value::Text("key".into()), 1).own);
        assert!(rows(&page(&k, SOURCES, a).unwrap())
            .iter()
            .any(|r| r == "API key"));
        let r = set(&mut k, "src_forecast", &Value::Text("om".into()), 2);
        assert!(r.refetch);
        assert!(set(&mut k, "tile_moon", &Value::Bool(false), 3).own);
        assert!(!k.settings.tiles().contains(&"moon"));
        set(&mut k, "tile_moon", &Value::Bool(true), 4);
        assert_eq!(k.settings.tiles().len(), 12);
        assert!(
            !set(&mut k, "selected", &Value::Int(3), 5).own,
            "this phone's own isn't a page's"
        );
        assert!(set(&mut k, "n_every", &Value::Int(60), 6).reschedule);
        let n = page(&k, plenty_ui::settings::ids::NOTIFICATIONS, a).unwrap();
        assert!(rows(&n)
            .iter()
            .any(|r| r == "Emergencies get through Do Not Disturb"));
        let perm = page(&k, plenty_ui::settings::ids::PERMISSIONS, a).unwrap();
        assert!(rows(&perm).iter().any(|r| r == "Through Do Not Disturb"));
        let pr = privacy(&k);
        assert!(rows(&pr).iter().any(|r| r == "Share today's forecast"));
        let ps = pieces();
        assert!(ps.rough_location && ps.offline && ps.proxy && ps.sent);
        assert!(!ps.clipboard && !ps.share_privately);
        set(&mut k, "online_bom", &Value::Bool(false), 7);
        assert_eq!(k.settings.text("src_radar"), "off");
        assert_eq!(kinds(&k).len(), 2);
        assert_eq!(stays_here().len(), 6);
        assert!(
            page(&k, UNITS, a).is_some()
                && page(&k, TILES, a).is_some()
                && page(&k, WIDGETS, a).is_some()
        );
        assert_eq!(widget_setup(&k, 3).sections[0].rows.len(), 4);
        assert!(credits().iter().any(|c| c.contains("Socket Weather")));
    }
}
