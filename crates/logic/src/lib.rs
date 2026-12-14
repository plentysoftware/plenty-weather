//! Plenty Weather's app logic, with no screens: what the Slint app (`crates/app`) and the shell's hooks
//! (notification buttons, widgets, the today door, background jobs) all use.
//!
//! - [`phone::Phone`]: everything the logic asks of the phone and the network (the shell and Plenty Core's network
//!   pieces on Android, a fake in tests).
//! - [`keep`]: what's kept (0.20.4's `places.json` as it is, `weather-app.json` for the rest) and the takeover of
//!   0.20.4's settings, radar, widgets, warnings already told, sync marks, bin and Plenty Connect details.
//! - [`fetch`]: one place's weather: every source asked side by side, each one's last answer kept.
//! - [`places`]: adding (search, a point, a map link, shared text, My location), removing to the bin, the order.
//! - [`radar`]: BOM's radar pictures over BOM's FTP, kept 3 hours (layers 30 days), and drawn together.
//! - [`views`]: what each tab shows, worked out apart from the screen.
//! - [`alerts`]: the background check (warnings, rain soon, the daily forecast) and its notifications.
//! - [`connect`]: one round with Plenty Connect (the two private records).
//! - [`data`]: Your data (Weather's file, Export everything, the settings file), Backups.
//! - [`devices`]: Sync through a folder.
//! - [`widgets`]: the widgets, the tile's and shortcuts' places.
//! - [`door`]: the today table Plenty Clock reads.
//! - [`check`]: the connection check.
//! - [`pages`]: Weather's own Settings pages and what the shared ones need.

#![cfg_attr(
    test,
    allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::indexing_slicing
    )
)]

use std::collections::HashMap;
use std::sync::OnceLock;

pub mod alerts;
pub mod check;
pub mod connect;
pub mod data;
pub mod devices;
pub mod door;
pub mod fetch;
pub mod keep;
pub mod net;
pub mod pages;
pub mod phone;
pub mod picture;
pub mod places;
pub mod radar;
pub mod views;
pub mod widgets;

#[cfg(test)]
pub mod fake;

fn app_words() -> &'static HashMap<String, String> {
    static T: OnceLock<HashMap<String, String>> = OnceLock::new();
    T.get_or_init(|| {
        let v: serde_json::Value =
            serde_json::from_str(include_str!("../words/app.json")).unwrap_or_default();
        v.get("words")
            .and_then(serde_json::Value::as_object)
            .map(|o| {
                o.iter()
                    .filter_map(|(k, v)| v.as_str().map(|s| (k.clone(), s.to_string())))
                    .collect()
            })
            .unwrap_or_default()
    })
}

/// A word: the app's own (`words/app.json`), Weather's (the engine's, 0.20.4's first), else Plenty Core's.
pub fn w(key: &str) -> String {
    if let Some(v) = app_words().get(key) {
        return v.clone();
    }
    if weather::words::has(key) {
        weather::words::w(key)
    } else {
        plenty_ui::words::word(key).to_string()
    }
}

/// Whether there's a word for `key` anywhere.
pub fn has_word(key: &str) -> bool {
    app_words().contains_key(key)
        || weather::words::has(key)
        || plenty_ui::words::word(key) != key
}

/// A word with its blanks filled (`%s`, `%1$s`, `%d`).
pub fn fill(key: &str, args: &[&str]) -> String {
    weather::words::fill_text(&w(key), args)
}

/// A counted word (`key#one` or `key#other`).
pub fn count(key: &str, n: i64) -> String {
    let k = if n == 1 {
        format!("{key}#one")
    } else {
        format!("{key}#other")
    };
    fill(&k, &[&n.to_string()])
}

/// The app colour (0.20.4's `plenty_default_bar`).
pub const BAR: u32 = 0x1D5FA6;
/// The accent.
pub const ACCENT: u32 = 0xF5B82E;
/// The app's name in the collection, the Keystore key and backups (`weather`).
pub const APP: &str = "weather";
/// The app's ID.
pub const APP_ID: &str = "org.plentysoftware.weather";
/// The version.
pub const VERSION: &str = "0.21.0";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn words_come_from_every_list() {
        assert_eq!(w("w_radar_title"), "Live radar from BOM");
        assert_eq!(w("wa_your_places"), "Your places");
        assert_eq!(w("cancel"), "Cancel");
        assert_eq!(count("w_imported", 2), "Added 2 places");
        // the app's words never replace 0.20.4's
        for k in app_words().keys() {
            assert!(!weather::words::has(k), "{k} is already Weather's");
        }
    }
}
