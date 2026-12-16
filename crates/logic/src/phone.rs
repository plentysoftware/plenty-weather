//! What Weather's logic asks of the phone and the network. On Android the app's `android.rs` answers through Plenty
//! Core's shell; in tests, [`crate::fake`] answers and remembers what was asked. The network calls have Plenty
//! Core's own pieces as their defaults (`plenty_sync::http::fetch_limited`, `plenty_sync::socket`), so the phone side
//! only overrides what needs Android; everything else has a harmless default.

use std::path::PathBuf;

use crate::net;

/// One notification: its tap opens the app at `open`, its buttons open the app at their places.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Note {
    /// The app's own number for it: showing the same number again replaces it.
    pub id: i32,
    /// The channel.
    pub channel: String,
    /// Its title.
    pub title: String,
    /// Its words.
    pub text: String,
    /// Where a tap opens the app ("alerts:<place>").
    pub open: String,
    /// Up to two buttons: (words, where it opens the app).
    pub buttons: Vec<(String, String)>,
}

/// A notification channel to make (made again each start: Android keeps the person's choices).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChannelSpec {
    /// Its id (0.20.4's).
    pub id: String,
    /// Its name.
    pub name: String,
    /// What it's for.
    pub description: String,
    /// 1 low, 3 default, 4 high (Android's numbers).
    pub importance: i32,
    /// May sound through Do Not Disturb.
    pub through_dnd: bool,
}

/// An open conversation with BOM's FTP server, logged in and in binary mode.
pub trait FtpConn {
    /// Changes folder (only BOM's).
    fn cwd(&mut self, dir: &str) -> Result<(), String>;
    /// The names of the files matching `pattern` (none when nothing matches).
    fn list(&mut self, pattern: &str) -> Result<Vec<String>, String>;
    /// One file.
    fn get(&mut self, name: &str) -> Result<Vec<u8>, String>;
}

/// The phone, as Weather's logic sees it.
pub trait Phone {
    /// Now, in ms since 1970.
    fn now(&self) -> i64;
    /// The phone's time zone (an IANA name, "Australia/Brisbane").
    fn zone(&self) -> String;
    /// The app's own `files` folder (None: nothing is kept, as on a computer).
    fn files(&self) -> Option<PathBuf>;
    /// The app's cache folder (radar pictures, map tiles).
    fn cache(&self) -> Option<PathBuf> {
        None
    }
    /// The phone's region ("AU").
    fn country(&self) -> String {
        "AU".into()
    }
    /// The phone's own 12 or 24-hour choice.
    fn phone_24(&self) -> Option<bool> {
        None
    }
    /// Fetches an https address under Weather's limits (6 s to connect, 15 s in all, 4 MB): its text, or why not.
    fn fetch(&self, url: &str) -> Result<String, String> {
        net::fetch(url)
    }
    /// Asks OpenStreetMap's Nominatim (a point's name outside Australia): at most one request a second, with its own
    /// User-Agent naming the app and its code.
    fn fetch_nominatim(&self, url: &str) -> Result<String, String> {
        net::fetch_nominatim(url)
    }
    /// Fetches every address side by side (each under [`Phone::fetch`]'s limits); `answered` hears each one as it
    /// comes (how many so far).
    fn fetch_all(
        &self,
        urls: &[String],
        answered: &(dyn Fn(usize) + Sync),
    ) -> Vec<Result<String, String>> {
        net::fetch_all(urls, answered)
    }
    /// Where a short map link points (one request to its owner, only after the person says yes).
    fn look_up(&self, link: &str) -> Option<(f64, f64)> {
        net::look_up(link)
    }
    /// Opens a conversation with BOM's FTP server.
    fn ftp(&self) -> Result<Box<dyn FtpConn>, String> {
        net::BomFtp::open().map(|f| Box::new(f) as Box<dyn FtpConn>)
    }
    /// Rough location, once (blocks: call it away from the screen's thread): (lat, lon), or why not in words.
    fn locate(&self) -> Result<(f64, f64), String> {
        Err(crate::w("w_location_failed"))
    }
    /// Whether rough location is allowed.
    fn location_allowed(&self) -> bool {
        false
    }
    /// Whether the phone's location is on.
    fn location_on(&self) -> bool {
        true
    }
    /// Makes a notification channel.
    fn make_channel(&self, _ch: &ChannelSpec) {}
    /// Shows a notification.
    fn notify(&self, _note: &Note) {}
    /// Takes a notification away.
    fn cancel_note(&self, _id: i32) {}
    /// Whether Weather may show notifications at all.
    fn notifications_allowed(&self) -> bool {
        true
    }
    /// Whether Weather has Do Not Disturb access.
    fn dnd_allowed(&self) -> bool {
        false
    }
    /// Draws the home-screen widgets again.
    fn widgets_changed(&self) {}
    /// The widgets on the home screen, by id.
    fn widget_ids(&self) -> Vec<i32> {
        Vec::new()
    }
    /// The icon's shortcuts (id, words, icon, place).
    fn set_shortcuts(&self, _list: &[(String, String, String, String)]) {}
    /// Runs the background job `job` soon, on a network when `network`.
    fn run_job(&self, _job: &str, _network: bool) {}
    /// Runs the background job `job` once, `secs` seconds from now (no network needed).
    fn run_later(&self, _job: &str, _secs: i64) {}
    /// Runs the job every so many minutes, or stops it with 0.
    fn every(&self, _job: &str, _minutes: i64) {}
    /// Whether the app is open on the screen now.
    fn app_open(&self) -> bool {
        false
    }
    /// A line in the phone's log: ids and counts only, never a place.
    fn log(&self, _line: &str) {}
    /// A secret kept sealed by the Keystore (the Open-Meteo key `om_key`).
    fn secret(&self, _name: &str) -> Option<String> {
        None
    }
    /// Keeps (or with None forgets) a sealed secret.
    fn keep_secret(&self, _name: &str, _value: Option<&str>) -> Result<(), String> {
        Ok(())
    }
}

/// The phone's time zone, as jiff knows it (UTC when the name isn't known).
pub fn tz(phone: &dyn Phone) -> jiff::tz::TimeZone {
    jiff::tz::TimeZone::get(&phone.zone()).unwrap_or(jiff::tz::TimeZone::UTC)
}

/// The phone's local date and time now.
pub fn local_now(phone: &dyn Phone) -> jiff::civil::DateTime {
    jiff::Timestamp::from_millisecond(phone.now())
        .unwrap_or(jiff::Timestamp::UNIX_EPOCH)
        .to_zoned(tz(phone))
        .datetime()
}

/// Minutes after the phone's local midnight now.
pub fn minutes_now(phone: &dyn Phone) -> i64 {
    let d = local_now(phone);
    i64::from(d.hour()) * 60 + i64::from(d.minute())
}

/// Makes Weather's four channels with 0.20.4's ids, before anything is shown.
pub fn make_channels(phone: &dyn Phone, s: &weather::settings::Settings) {
    use weather::notify::{Channel, Importance};
    for ch in [
        Channel::Urgent,
        Channel::Warnings,
        Channel::Rain,
        Channel::Daily,
    ] {
        phone.make_channel(&ChannelSpec {
            id: ch.id().into(),
            name: ch.name(),
            description: ch.description(),
            importance: match ch.importance() {
                Importance::High => 4,
                Importance::Default => 3,
                Importance::Low => 2,
            },
            through_dnd: ch.bypass_dnd(s),
        });
    }
}
