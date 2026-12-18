//! Plenty Weather in Rust (design handover 1.1.0): the screens wired to Weather's logic (`weather-logic`), the
//! engine (`weather`) and Plenty Core's pieces (`plenty-ui`, `plenty-shell`, `plenty-sync`). What's kept is shared
//! with the shell's hooks (`kept`); the phone is reached only through [`AppPhone`], and the network only away from
//! the screen's thread through its [`AppPhone::worker`].
//!
//! - `tabs`: the main screen: the top bar, Today, Hourly, Week, Alerts, fetching and swiping between places.
//! - `places`: Your places, Settings › Places, Pick on a map and every way of adding a place.
//! - `radar`: the Radar tab.
//! - `settings`: Settings, Your data, Backups, Plenty Connect, the bin, the connection check.
//! - `othersync`: Other ways to sync's Sync with another device (pairing, Sync now, Unpair) on Plenty Core's runner.

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};

use plenty_sync::family::PairOffer;
use plenty_sync::phone::runner::{PairProblem, Ran};
use plenty_ui::region::Region;
use plenty_ui::settings::SyncNow;
use plenty_ui::shared::Nav;
use slint::{ComponentHandle, Image, ModelRc, SharedString, VecModel, Weak};
use weather::model::Weather;
use weather_logic::keep::Kept;
use weather_logic::phone::Phone;
use weather_logic::{fill, w, ACCENT, BAR};

// Slint's generated code isn't held to Weather's lints (it indexes and unwraps its own layout caches)
#[allow(
    clippy::all,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::panic,
    missing_docs
)]
mod ui {
    slint::include_modules!();
}
pub use ui::*;

plenty_ui::slint_glue!(WeatherWindow, app_icon);
plenty_ui::colour_glue!(WeatherWindow, 6);
plenty_ui::lock_glue!(WeatherWindow);
// Join Plenty Connect, the one join flow (Plenty Core 0.33.0): `join_open`, `join_back`, `join_close`
plenty_ui::join_glue!(WeatherWindow);

#[cfg(target_os = "android")]
mod android;
pub mod kept;
mod othersync;
mod places;
mod radar;
mod settings;
mod tabs;

/// Weather's own icons (`ui/icons`): the tabs, the places' rows, Settings rows and the weather pictures.
fn app_icon(name: &str) -> Option<&'static [u8]> {
    Some(match name {
        "today" => include_bytes!("../ui/icons/today.svg"),
        "hourly" => include_bytes!("../ui/icons/hourly.svg"),
        "week" => include_bytes!("../ui/icons/week.svg"),
        "radar" => include_bytes!("../ui/icons/radar.svg"),
        "alerts" => include_bytes!("../ui/icons/alerts.svg"),
        "place" => include_bytes!("../ui/icons/place.svg"),
        "my_location" => include_bytes!("../ui/icons/my_location.svg"),
        "map" => include_bytes!("../ui/icons/map.svg"),
        "link" => include_bytes!("../ui/icons/link.svg"),
        "import" => include_bytes!("../ui/icons/import.svg"),
        "tiles" => include_bytes!("../ui/icons/tiles.svg"),
        "widget" => include_bytes!("../ui/icons/widget.svg"),
        "sources" => include_bytes!("../ui/icons/sources.svg"),
        "units" => include_bytes!("../ui/icons/units.svg"),
        "check" => include_bytes!("../ui/icons/check.svg"),
        "up" => include_bytes!("../ui/icons/up.svg"),
        "down" => include_bytes!("../ui/icons/down.svg"),
        "wx_sun" => include_bytes!("../ui/icons/wx_sun.svg"),
        "wx_moon" => include_bytes!("../ui/icons/wx_moon.svg"),
        "wx_cloud_sun" => include_bytes!("../ui/icons/wx_cloud_sun.svg"),
        "wx_cloud_moon" => include_bytes!("../ui/icons/wx_cloud_moon.svg"),
        "wx_cloud" => include_bytes!("../ui/icons/wx_cloud.svg"),
        "wx_fog" => include_bytes!("../ui/icons/wx_fog.svg"),
        "wx_wind" => include_bytes!("../ui/icons/wx_wind.svg"),
        "wx_showers" => include_bytes!("../ui/icons/wx_showers.svg"),
        "wx_rain" => include_bytes!("../ui/icons/wx_rain.svg"),
        "wx_storm" => include_bytes!("../ui/icons/wx_storm.svg"),
        "wx_snow" => include_bytes!("../ui/icons/wx_snow.svg"),
        _ => return None,
    })
}

thread_local! {
    static ICONS: RefCell<HashMap<String, Image>> = RefCell::new(HashMap::new());
}

/// An icon by name: Weather's own, else Plenty Core's (made once).
pub(crate) fn icon(name: &str) -> Image {
    ICONS.with(|c| {
        if let Some(i) = c.borrow().get(name) {
            return i.clone();
        }
        let img = app_icon(name)
            .or_else(|| plenty_ui::icons::svg(name))
            .and_then(|b| Image::load_from_svg_data(b).ok())
            .unwrap_or_default();
        c.borrow_mut().insert(name.to_string(), img.clone());
        img
    })
}

/// A picture from the logic as Slint's image.
pub(crate) fn image_of(p: &weather_logic::picture::Picture) -> Image {
    let buf =
        slint::SharedPixelBuffer::<slint::Rgba8Pixel>::clone_from_slice(&p.rgba, p.width, p.height);
    Image::from_rgba8(buf)
}

/// The app's own icon, for the Settings main page's header card.
const APP_ICON: &[u8] = include_bytes!("../../../docs/icon.svg");

/// A file handed back: its bytes, or None when nothing was picked.
pub type GotFile = Box<dyn FnOnce(Option<Vec<u8>>) + Send>;
/// A picked address or scanned code, or None.
pub type GotText = Box<dyn FnOnce(Option<String>) + Send>;
/// A phone the network work can take to another thread.
pub type Worker = Arc<dyn Phone + Send + Sync>;

/// A phone for work away from the screen: Plenty Core's network, the app's folders, and nothing of Android's.
pub struct NetPhone {
    /// The app's files.
    pub files: Option<std::path::PathBuf>,
    /// The app's cache.
    pub cache: Option<std::path::PathBuf>,
    /// The phone's zone.
    pub zone: String,
}

impl Phone for NetPhone {
    fn now(&self) -> i64 {
        now_ms()
    }
    fn zone(&self) -> String {
        self.zone.clone()
    }
    fn files(&self) -> Option<std::path::PathBuf> {
        self.files.clone()
    }
    fn cache(&self) -> Option<std::path::PathBuf> {
        self.cache.clone()
    }
}

/// What the screens need from the phone besides what Weather's logic needs (the shell on Android).
pub trait AppPhone: Phone {
    /// A phone for work on another thread (fetching, the radar, location, the connection check).
    fn worker(&self) -> Worker {
        Arc::new(NetPhone {
            files: self.files(),
            cache: self.cache(),
            zone: self.zone(),
        })
    }
    /// Opens a link (the privacy policy, feedback, Help, a map app).
    fn open_link(&self, _url: &str) {}
    /// Is this app genuine? From how it's signed (None: the phone didn't say).
    fn genuine(&self) -> Option<bool> {
        None
    }
    /// The privacy round's switches applied (Plenty Core 0.33.0's `privacy_round::start` and `apply`): a proxy
    /// that can't be used, in words.
    fn privacy_apply(
        &self,
        _pieces: plenty_ui::privacy::Pieces,
        shared: &plenty_ui::shared::Shared,
    ) -> Option<String> {
        plenty_sync::outside::set(shared.offline, &shared.proxy)
            .err()
            .map(|e| e.to_string())
    }
    /// The privacy round's part of Settings (`privacy_round::privacy`).
    fn privacy_now(
        &self,
        pieces: plenty_ui::privacy::Pieces,
        genuine: Option<bool>,
        now: i64,
        offset: i64,
    ) -> plenty_ui::privacy::Privacy {
        plenty_ui::privacy::Privacy {
            pieces,
            genuine,
            sent: Vec::new(),
            now: (now, offset),
        }
    }
    /// What this app sent's Clear this list, answered by the privacy round: true when it was that.
    fn privacy_action(&self, _id: &str) -> bool {
        false
    }
    /// Join Plenty Connect's phone side (Plenty Core 0.33.0's `ShellJoin`). None off a phone.
    fn join_host(
        &self,
        _syncs: Vec<String>,
        _join: Box<dyn Fn(plenty_sync::link::JoinLink, bool) -> Result<(), String>>,
    ) -> Option<Rc<dyn plenty_ui::join_start::Host>> {
        None
    }
    /// Send feedback's details: the app's version, Android's and the phone's model.
    fn feedback_details(&self) -> String {
        String::new()
    }
    /// Asks Android to add the Radar tile: Some(true) added or there, Some(false) not, None can't ask (Android 12
    /// and older: say how).
    fn request_tile(&self, then: Box<dyn FnOnce(Option<bool>) + Send>) {
        then(None)
    }
    /// Opens another app (Plenty Maps): true when it opened, false when its page was opened instead.
    fn open_app(&self, _package: &str) -> bool {
        false
    }
    /// Opened again while already open (a notification's button, the widget, a shortcut, the Radar tile, a place
    /// shared in, the app-settings button): where, or None when nothing new came in. Some(None): opened plainly.
    fn new_opening(&self) -> Option<Option<String>> {
        None
    }
    /// Whether some app opens the link.
    fn can_open(&self, _url: &str) -> bool {
        false
    }
    /// One of Android's own settings pages (`notifications`, `app`, `accessibility`, `location`, `battery`,
    /// `notification_policy`).
    fn open_system(&self, _page: &str) {}
    /// Hide from screenshots.
    fn secure_screen(&self, _on: bool) {}
    /// Starts noticing screenshot tries.
    fn watch_screenshots(&self) {}
    /// A screenshot was tried since last asked.
    fn screenshot_tried(&self) -> bool {
        false
    }
    /// The phone can say when a screenshot is tried.
    fn can_notice_screenshots(&self) -> bool {
        false
    }
    /// Android's version, for feedback and the check's results.
    fn android(&self) -> String {
        String::new()
    }
    /// Copies text.
    fn copy(&self, _text: &str) {}
    /// What's on the clipboard.
    fn paste(&self) -> Option<String> {
        None
    }
    /// Android's share sheet with words.
    fn share_text(&self, _title: &str, _words: &str) {}
    /// Android's share sheet with a file.
    fn share_file(&self, _name: &str, _mime: &str, _bytes: &[u8]) -> Result<(), String> {
        Err(w("plenty_move_failed"))
    }
    /// Saves a file where the person picks; `then` hears whether it was written.
    fn save_file(
        &self,
        _name: &str,
        _mime: &str,
        _bytes: Vec<u8>,
        then: Box<dyn FnOnce(bool) + Send>,
    ) {
        then(false);
    }
    /// Opens a file the person picks.
    fn open_file(&self, then: GotFile) {
        then(None);
    }
    /// Picks a folder (kept across restarts): its address.
    fn pick_folder(&self, then: GotText) {
        then(None);
    }
    /// Scans a QR code with the camera.
    fn scan_code(&self, _prompt: &str, then: GotText) {
        then(None);
    }
    /// Android's fingerprint prompt: 1 recognised, 0 cancelled, -1 none set up.
    fn ask_fingerprint(&self, then: Box<dyn FnOnce(i32) + Send>) {
        then(-1);
    }
    /// Asks for a permission (`notifications`, `location`, `camera`).
    fn ask(&self, _permission: &str) {}
    /// Whether the camera is allowed.
    fn camera_allowed(&self) -> bool {
        false
    }
    /// Whether battery saving may hold Weather back.
    fn battery_restricted(&self) -> bool {
        false
    }
    /// Asks the home screen to place a Weather widget; false: show the how-to.
    fn pin_widget(&self) -> bool {
        false
    }
    /// A `geo:` link or text another app handed in when Weather was opened.
    fn shared_in(&self) -> Option<String> {
        None
    }
    /// The backup password is set.
    fn has_backup_password(&self) -> bool {
        false
    }
    /// Sets (or with None clears) the backup password, sealed by the Keystore.
    fn set_backup_password(&self, _password: Option<&str>) -> Result<(), String> {
        Err(w("plenty_move_failed"))
    }
    /// A backup into a picked folder (Plenty Core's `schedule::run`): the newest `keep` stay.
    fn backup_into(
        &self,
        _tree: &str,
        _bytes: &[u8],
        _name: &str,
        _local: &str,
        _keep: usize,
    ) -> Result<(), String> {
        Err(w("wa_backup_where"))
    }
    /// This phone's Wi-Fi address and the app's package, for sending over the Wi-Fi.
    fn nearby(&self) -> Option<(String, String)> {
        None
    }
    /// This phone's name ("Pixel 9a").
    fn device_name(&self) -> String {
        "Phone".into()
    }
    /// Plenty Connect's client (None on a computer).
    fn client(&self) -> Option<Arc<plenty_sync::Client>> {
        None
    }
    /// Another Plenty app on this phone that's joined: its package and what it says.
    fn joined_here(&self) -> Option<(String, plenty_sync::family::Status)> {
        None
    }
    /// A join link for Weather from another joined Plenty app on this phone.
    fn code_from(&self, _package: &str) -> Result<plenty_sync::link::JoinLink, String> {
        Err(w("plenty_connect_bad_link"))
    }
    /// Where Sync with another device keeps its pairings on this phone (Plenty Core's, 0.20.4's place); None on a
    /// computer, where the page isn't offered.
    fn sync_keep(&self) -> Option<Arc<plenty_sync::phone::keep::Keep>> {
        None
    }
    /// One sync with the paired devices, away from the screen (listening for up to `listen_ms`); `manual`: Sync now.
    /// `then` hears what it did.
    fn other_sync(&self, _listen_ms: i64, _manual: bool, then: Box<dyn FnOnce(Ran) + Send>) {
        then(Ran::default());
    }
    /// Pairs with another device: shows this phone's code (`scanned` None: `show` hears the code's link) or uses the
    /// scanned one; `check` asks whether the six digits match. `stop` ends showing the code. `then` hears the other
    /// device's name.
    fn pair(
        &self,
        _scanned: Option<String>,
        _show: Box<dyn Fn(String) + Send + Sync>,
        _check: Box<dyn Fn(String, String) -> bool + Send + Sync>,
        _stop: Arc<AtomicBool>,
        then: Box<dyn FnOnce(Result<String, PairProblem>) + Send>,
    ) {
        then(Err(PairProblem::NoWifi));
    }
    /// Pairings in the other Plenty apps here that Weather hasn't got (`mine`: Weather's own pairings' ids).
    fn pair_offers(&self, _mine: Vec<String>, then: Box<dyn FnOnce(Vec<PairOffer>) + Send>) {
        then(Vec::new());
    }
    /// The other Plenty apps here that use the pairing `id` too.
    fn pair_used_by(&self, _id: String, then: Box<dyn FnOnce(Vec<String>) + Send>) {
        then(Vec::new());
    }
    /// Unpairs `id` in every Plenty app here.
    fn unpair_everywhere(&self, _id: String) {}
    /// Another app's name, by its package.
    fn app_label(&self, _package: &str) -> Option<String> {
        None
    }
}

/// The radar view on screen.
#[derive(Default)]
pub(crate) struct RadarSt {
    /// (place, radar, km) shown.
    pub key: Option<(String, String, i64)>,
    pub playback: Option<plenty_ui::frames::Playback>,
    /// Each picture and its time.
    pub frames: Vec<(Image, i64)>,
    pub below: Vec<Image>,
    pub above: Vec<Image>,
    /// Bumped on every Play, Pause and new view, so an older timer stops.
    pub run: u32,
    pub status: String,
    pub problem: String,
    pub loading: bool,
}

/// Pick on a map.
pub(crate) struct MapSt {
    pub view: plenty_ui::map::MapView,
    pub tiles: HashMap<(u8, u32, u32), Image>,
    pub fetching: bool,
    pub named: Option<weather::place::Place>,
}

/// What's on screen besides what's kept.
pub(crate) struct Ui {
    pub k: Arc<Mutex<Kept>>,
    pub nav: Nav,
    pub tab: usize,
    pub country: String,
    /// The place showing's weather (None: nothing yet).
    pub wx: Option<Weather>,
    /// The first load: (answered, of).
    pub loading: Option<(usize, usize)>,
    /// Nothing came: why.
    pub failed: Option<String>,
    pub fetching: HashSet<String>,
    pub chip: usize,
    pub open_days: HashSet<usize>,
    /// Warnings open on Alerts, with their words once fetched.
    pub open_warnings: HashMap<String, String>,
    pub radar: RadarSt,
    pub map: Option<MapSt>,
    pub results: Vec<weather::place::Place>,
    pub searching: u32,
    /// A choice dialog open for something of Weather's: what, and its values.
    pub choosing: Option<(String, Vec<String>)>,
    /// What the confirm dialog does (and its other button).
    pub confirming: Option<String>,
    /// What the text dialog is for.
    pub text_for: String,
    /// The place a ⋮ menu is open for.
    pub menu_for: Option<String>,
    /// The widget being set up.
    pub widget_setup: Option<i64>,
    /// A short link waiting for yes: (the link, a name from the text).
    pub short_link: Option<(String, Option<String>)>,
    /// Bumped when the progress window is cancelled.
    pub progress_run: u32,
    /// Where Use my location goes once Android has answered.
    pub want_location: bool,
    /// My location was looked at this open.
    pub mine_checked: bool,
    /// Is this app genuine? (About), asked once at the start.
    pub genuine: Option<bool>,
    /// A place shared in before first open, added after Start fresh.
    pub pending_place: Option<String>,
    /// The screen Pick on a map was opened from (4: Settings › Places).
    pub map_from: i32,
    pub check: Vec<weather::check::Outcome>,
    pub ss_back: i32,
    pub join_link: Option<plenty_sync::link::JoinLink>,
    /// Choose what to export (None) or import (the file).
    pub picking: Option<Option<Vec<u8>>>,
    pub pass_for: String,
    pub locked_file: Option<Vec<u8>>,
    pub sync_now: SyncNow,
    pub welcome: Option<(String, plenty_sync::family::Status)>,
}

impl Ui {
    pub fn t(&self) -> std::sync::MutexGuard<'_, Kept> {
        kept::lock(&self.k)
    }

    pub fn region(&self, phone: &dyn AppPhone) -> Region {
        Region::new(
            self.t().shared.region.clone(),
            &self.country,
            None,
            phone.phone_24(),
        )
    }

    pub fn ctx(&self, phone: &dyn AppPhone) -> plenty_ui::shared::Ctx {
        let t = self.t();
        let n = t.widgets.len().max(phone.widget_ids().len());
        plenty_ui::shared::Ctx {
            app: weather_logic::pages::app(n),
            bar: BAR,
            accent: ACCENT,
            phone_country: self.country.clone(),
            // Weather shows no calendar: Format's example follows the region's own first day
            phone_first_day: None,
            today: today(),
            licence: "GPL-3.0".into(),
            credits: weather_logic::pages::credits(),
            internet: true,
            your_data: vec![plenty_ui::settings::make::section(
                None,
                vec![plenty_ui::settings::make::note(&w("w_your_data_note"))],
            )],
            lock: (t.lock.on, t.lock.after_ms),
            online: weather_logic::pages::online(&t),
            privacy: self.privacy(phone),
        }
    }

    /// The privacy round's pieces Weather turns on, Is this app genuine? and What this app sent (Plenty Core
    /// 0.33.0's `privacy_round`).
    pub fn privacy(&self, phone: &dyn AppPhone) -> plenty_ui::privacy::Privacy {
        let now = now_ms();
        let offset = jiff::Timestamp::from_millisecond(now)
            .map(|t| {
                jiff::tz::TimeZone::get(&phone.zone())
                    .map(|z| i64::from(z.to_offset(t).seconds()) * 1000)
                    .unwrap_or(0)
            })
            .unwrap_or(0);
        phone.privacy_now(weather_logic::pages::pieces(), self.genuine, now, offset)
    }
}

/// Offline mode, the proxy and What this app sent from the settings (Plenty Core 0.33.0's `privacy_round` on a
/// phone), at the start, when they change and before a job run without the app open. A proxy that can't be used is
/// refused and its problem given back.
pub(crate) fn apply_outside(
    phone: &dyn AppPhone,
    shared: &plenty_ui::shared::Shared,
) -> Option<String> {
    phone.privacy_apply(weather_logic::pages::pieces(), shared)
}

pub(crate) fn now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| i64::try_from(d.as_millis()).unwrap_or(0))
        .unwrap_or(0)
}

fn today() -> (i32, u32, u32) {
    jiff::Timestamp::from_millisecond(now_ms())
        .map(|t| {
            let d = t.to_zoned(jiff::tz::TimeZone::system()).date();
            (i32::from(d.year()), d.month() as u32, d.day() as u32)
        })
        .unwrap_or((2026, 1, 1))
}

pub(crate) fn strings(v: Vec<String>) -> ModelRc<SharedString> {
    ModelRc::new(VecModel::from(
        v.into_iter().map(SharedString::from).collect::<Vec<_>>(),
    ))
}

pub(crate) fn colour(c: u32) -> slint::Color {
    slint::Color::from_rgb_u8((c >> 16) as u8, (c >> 8) as u8, c as u8)
}

pub(crate) fn say(win: &WeatherWindow, text: Option<String>) {
    if let Some(t) = text.filter(|t| !t.is_empty()) {
        win.set_message(t.into());
    }
}

/// The ⋮ menu: (words, ticked, red).
pub(crate) fn menu(win: &WeatherWindow, items: &[(String, bool, bool)]) {
    let m: Vec<MenuItem> = items
        .iter()
        .map(|(t, ticked, danger)| MenuItem {
            title: t.clone().into(),
            line: SharedString::new(),
            ticked: *ticked,
            danger: *danger,
        })
        .collect();
    win.set_menu_items(ModelRc::new(VecModel::from(m)));
    win.set_menu(1);
}

/// A choice dialog for something of Weather's: (value, words).
pub(crate) fn choose(
    win: &WeatherWindow,
    st: &mut Ui,
    what: &str,
    title: &str,
    body: &str,
    options: Vec<(String, String)>,
    now: &str,
) {
    win.set_choice_title(title.into());
    win.set_choice_body(body.into());
    win.set_choice_index(options.iter().position(|(v, _)| v == now).unwrap_or(0) as i32);
    win.set_choice_options(strings(options.iter().map(|(_, n)| n.clone()).collect()));
    st.choosing = Some((what.into(), options.into_iter().map(|(v, _)| v).collect()));
    win.set_dialog(1);
}

/// The confirm dialog: `what` is what its main button does; `other` an optional third button.
#[allow(clippy::too_many_arguments)]
pub(crate) fn confirm(
    win: &WeatherWindow,
    st: &mut Ui,
    what: &str,
    title: &str,
    body: &str,
    button: &str,
    cancel: &str,
    danger: bool,
) {
    st.confirming = Some(what.into());
    win.set_confirm_title(title.into());
    win.set_confirm_body(body.into());
    win.set_confirm_button(button.into());
    win.set_confirm_cancel(cancel.into());
    win.set_confirm_other(SharedString::new());
    win.set_confirm_danger(danger);
    win.set_dialog(5);
}

/// The text dialog.
#[allow(clippy::too_many_arguments)]
pub(crate) fn ask_text(
    win: &WeatherWindow,
    st: &mut Ui,
    what: &str,
    title: &str,
    body: &str,
    label: &str,
    hint: &str,
    info: &str,
    text: &str,
    secret: bool,
) {
    st.text_for = what.into();
    win.set_text_title(title.into());
    win.set_text_body(body.into());
    win.set_text_label(label.into());
    win.set_text_hint(hint.into());
    win.set_text_info(info.into());
    win.set_text_text(text.into());
    win.set_text_problem(SharedString::new());
    win.set_text_secret(secret);
    win.set_text_main(w("w_ok").into());
    win.set_dialog(22);
}

/// The progress window.
pub(crate) fn progress(win: &WeatherWindow, title: &str, line: &str) {
    win.set_pg_title(title.into());
    win.set_pg_line(line.into());
    win.set_dialog(31);
}

/// The open screen's state and its phone.
type Open = (Rc<RefCell<Ui>>, Rc<dyn AppPhone>);

thread_local! {
    /// The open screen's state and phone, for work handed back from another thread.
    static OPEN: RefCell<Option<Open>> = const { RefCell::new(None) };
}

/// Runs `f` on the screen's thread with the window, the state and the phone (work done elsewhere, handed back).
pub(crate) fn later(
    weak: Weak<WeatherWindow>,
    f: impl FnOnce(&WeatherWindow, &mut Ui, &dyn AppPhone) + Send + 'static,
) {
    let _ = slint::invoke_from_event_loop(move || {
        let Some(win) = weak.upgrade() else { return };
        OPEN.with(|o| {
            let o = o.borrow();
            let Some((st, phone)) = o.as_ref() else {
                return;
            };
            let Ok(mut s) = st.try_borrow_mut() else {
                // busy: try again in a moment
                let weak = win.as_weak();
                let phone = phone.clone();
                let st = st.clone();
                slint::Timer::single_shot(std::time::Duration::from_millis(50), move || {
                    if let (Some(win), Ok(mut s)) = (weak.upgrade(), st.try_borrow_mut()) {
                        f(&win, &mut s, phone.as_ref());
                    }
                });
                return;
            };
            f(&win, &mut s, phone.as_ref());
        });
    });
}

/// Writes a backup into a folder: (folder, bytes, name, local time, how many to keep).
pub type BackupInto<'a> = dyn Fn(&str, &[u8], &str, &str, usize) -> Result<(), String> + 'a;

fn local_stamp(phone: &dyn Phone) -> String {
    let d = weather_logic::phone::local_now(phone);
    format!(
        "{:04}-{:02}-{:02}-{:02}{:02}",
        d.year(),
        d.month(),
        d.day(),
        d.hour(),
        d.minute()
    )
}

/// Back up now (and the scheduled one): to the folder, and a copy on Plenty Connect when that's on.
pub fn back_up(
    phone: &dyn Phone,
    client: Option<Arc<plenty_sync::Client>>,
    into: &BackupInto<'_>,
    k: &Arc<Mutex<Kept>>,
) -> Result<(), String> {
    let (name, bytes, folder, keep, to_connect) = {
        let t = kept::lock(k);
        let (name, bytes) = weather_logic::data::backup(&t, weather_logic::phone::local_now(phone));
        (
            name,
            bytes,
            t.own.backup_folder.clone(),
            weather_logic::data::keep(&t),
            t.own.backup_to_connect,
        )
    };
    let client = client.filter(|c| c.is_joined());
    if folder.is_none() && !(to_connect && client.is_some()) {
        return Err(w("wa_backup_where"));
    }
    let mut result = Ok(());
    if let Some(tree) = &folder {
        result = into(tree, &bytes, &name, &local_stamp(phone), keep);
    }
    if let (true, Some(c)) = (to_connect, client) {
        if let Err(e) = c.upload(
            &format!("/api/v1/backups?app=weather&name={name}"),
            &bytes,
            "application/json",
        ) {
            if result.is_ok() && folder.is_none() {
                result = Err(e.message);
            }
        }
    }
    let mut t = kept::lock(k);
    weather_logic::data::noted(&mut t, &result, phone.now());
    t.save_app();
    result
}

/// What the app does as it's left (false) and comes back (true).
type Life = RefCell<Option<Box<dyn Fn(bool)>>>;

thread_local! {
    static LIFE: Life = const { RefCell::new(None) };
}

/// Android's Stop (false) and Start (true), from the app's start-up (android.rs).
pub(crate) fn lifecycle(back: bool) {
    LIFE.with(|l| {
        if let Some(f) = l.borrow().as_ref() {
            f(back);
        }
    });
}

macro_rules! on {
    ($win:ident, $st:ident, $phone:ident, $set:ident, || $body:block) => {
        on!($win, $st, $phone, $set, | | $body)
    };
    ($win:ident, $st:ident, $phone:ident, $set:ident, |$($arg:pat_param),*| $body:block) => {{
        let w2 = $win.as_weak();
        let $st = $st.clone();
        let $phone = $phone.clone();
        $win.$set(move |$($arg),*| {
            let Some($win) = w2.upgrade() else { return };
            let _ = (&$win, &$st, &$phone);
            $body
        });
    }};
}
pub(crate) use on;

/// Where the app was asked to open: `today:<place>`, `radar:<place>`, `alerts:<place>:<warning>`, `radar` (the
/// tile), `alerts`, `add_place` (the shortcuts), `widget_setup:<id>`.
/// Where Android's app-settings button opens the app (the shell's `SETTINGS_ACTION`, through 0.20.4's
/// `SettingsEntry`).
pub const SETTINGS_PLACE: &str = "settings";

pub(crate) fn open_at(win: &WeatherWindow, st: &mut Ui, phone: &dyn AppPhone, place: &str) {
    if place == SETTINGS_PLACE {
        settings::open(win, st, phone, None);
        return;
    }
    if let Some(widget) = plenty_shell::widget::setting_up(place) {
        settings::open_widget_setup(win, st, phone, i64::from(widget));
        return;
    }
    if place == weather_logic::widgets::ADD_PLACE {
        places::open_picker(win, st, phone, true);
        return;
    }
    let mut parts = place.splitn(3, ':');
    let tab = parts.next().unwrap_or_default();
    if let Some(id) = parts.next().filter(|id| !id.is_empty()) {
        let found = st.t().show_id(id);
        if found {
            st.t().save_app();
        }
    }
    if let Some(warning) = parts.next() {
        st.open_warnings.insert(warning.to_string(), String::new());
        tabs::read_warning(win, st, phone, warning, true);
    }
    let i = tabs::TAB_IDS.iter().position(|t| *t == tab).unwrap_or(0);
    st.tab = i;
    win.set_screen(0);
    tabs::show(win, st, phone);
    tabs::refresh(win, st, phone, false);
}

/// Runs the app in `win`. `opened_at`: where it was opened (a widget, a notification, the tile, a shortcut).
pub fn run(win: &WeatherWindow, phone: Rc<dyn AppPhone>, opened_at: Option<String>) {
    let k = kept::kept(phone.as_ref());
    {
        let mut t = kept::lock(&k);
        t.tidy_bin(phone.now());
        weather_logic::phone::make_channels(phone.as_ref(), &t.settings);
        weather_logic::alerts::schedule(phone.as_ref(), &t);
        weather_logic::widgets::tidy(&mut t, &phone.widget_ids());
        if t.full {
            t.save();
        }
    }
    phone.set_shortcuts(&weather_logic::widgets::shortcuts());
    let first = !kept::lock(&k).own.welcomed;
    let _ = apply_outside(phone.as_ref(), &kept::lock(&k).shared);
    let st = Rc::new(RefCell::new(Ui {
        k: k.clone(),
        nav: Nav::default(),
        tab: 0,
        country: phone.country(),
        wx: None,
        loading: None,
        failed: None,
        fetching: HashSet::new(),
        chip: 0,
        open_days: HashSet::from([0]),
        open_warnings: HashMap::new(),
        radar: RadarSt::default(),
        map: None,
        results: Vec::new(),
        searching: 0,
        choosing: None,
        confirming: None,
        text_for: String::new(),
        menu_for: None,
        widget_setup: None,
        short_link: None,
        progress_run: 0,
        want_location: false,
        mine_checked: false,
        check: Vec::new(),
        ss_back: 0,
        join_link: None,
        picking: None,
        pass_for: String::new(),
        locked_file: None,
        sync_now: SyncNow::Idle,
        welcome: None,
        genuine: phone.genuine(),
        pending_place: None,
        map_from: 0,
    }));
    OPEN.with(|o| *o.borrow_mut() = Some((st.clone(), phone.clone())));
    {
        let s = st.borrow();
        settings::apply_look(win, &s);
        let joined = phone.client().is_some_and(|c| c.is_joined());
        if joined {
            phone.every(weather_logic::alerts::SYNC_JOB, s.t().own.sync_minutes);
            phone.run_job(weather_logic::alerts::SYNC_JOB, true);
        }
        // the paired devices' background sync (pairings may have come from 0.20.4)
        let minutes = s.t().own.sync_minutes;
        othersync::schedule(phone.as_ref(), minutes, joined);
    }
    words(win);
    phone.watch_screenshots();
    if st.borrow().t().shared.hide_screens {
        phone.secure_screen(true);
    }
    settings::first_open_words(win);
    if first {
        // Use Plenty Connect? when another Plenty app here is joined is Plenty Core's join flow (0.33.0)
        win.set_screen(2);
    } else {
        win.set_screen(0);
        let mut s = st.borrow_mut();
        tabs::show(win, &mut s, phone.as_ref());
        tabs::refresh(win, &mut s, phone.as_ref(), false);
        places::check_mine(win, &mut s, phone.as_ref());
    }
    wire(win, &st, &phone);
    if first {
        // a place shared to Weather before first open is added once Start fresh is tapped (0.20.4 added it at once)
        st.borrow_mut().pending_place = phone.shared_in();
    } else {
        let shared = phone.shared_in();
        let mut s = st.borrow_mut();
        if let Some(place) = opened_at.as_deref() {
            open_at(win, &mut s, phone.as_ref(), place);
        }
        if let Some(text) = shared {
            places::from_text(win, &mut s, phone.as_ref(), &text, true);
        }
    }
    let lock = st.borrow().t().lock.clone();
    if lock.locks(now_ms()) {
        open_lock(win, plenty_ui::lock::Purpose::Open, &lock);
    }
}

/// Opened again while already open (PlentyActivity's new intent), handled as at the start: before 0.22.0 the app
/// named Android's NativeActivity, so a notification's button, the widget, a shortcut, the Radar tile or a place shared
/// in while Weather was open only brought it forward.
fn opened_again(win: &WeatherWindow, st: &Rc<RefCell<Ui>>, phone: &Rc<dyn AppPhone>) {
    let Some(opened) = phone.new_opening() else {
        return;
    };
    let Ok(mut s) = st.try_borrow_mut() else {
        return;
    };
    if !s.t().own.welcomed {
        return;
    }
    if let Some(place) = opened.as_deref() {
        open_at(win, &mut s, phone.as_ref(), place);
    }
    if let Some(text) = phone.shared_in() {
        places::from_text(win, &mut s, phone.as_ref(), &text, true);
    }
}

fn words(win: &WeatherWindow) {
    win.set_w_settings(w("settings").into());
    win.set_w_back(w("wa_back").into());
    win.set_w_switch(w("wa_switch_place").into());
    win.set_w_showing(w("w_showing").into());
    win.set_empty_line(format!("{} {}", w("w_empty_title"), w("wa_empty_line")).into());
    win.set_empty_button(w("w_add_place").into());
    win.set_empty_location(w("w_use_my_location").into());
    win.set_w_try_again(w("w_try_again").into());
    win.set_w_connection_check(w("w_connection_check").into());
    win.set_w_next_hour(w("w_next_hour").into());
    win.set_w_next_24(w("w_next_24").into());
    win.set_w_hourly(w("w_hourly").into());
    win.set_w_next_7(w("w_next_7").into());
    win.set_w_14_days(w("w_14_days").into());
    win.set_w_open(w("wa_open").into());
    win.set_w_closed(w("wa_closed").into());
    win.set_w_radar_title(w("w_radar_title").into());
    win.set_w_change(w("w_change").into());
    win.set_w_play(w("wa_play").into());
    win.set_w_pause(w("wa_pause").into());
    win.set_w_light(w("wa_key_light").into());
    win.set_w_heavy(w("wa_key_heavy").into());
    win.set_w_radar_credit(w("w_radar_credit").into());
    win.set_w_read(w("w_read_warning").into());
    win.set_w_hide(w("w_hide_warning").into());
    win.set_w_notify_title(w("w_notify_title").into());
    win.set_w_alerts(w("w_alerts").into());
    win.set_w_alerts_credit(w("w_credit_warnings_bom").into());
    win.set_w_your_places(w("w_your_places").into());
    win.set_w_search_place(w("w_search_hint").into());
    win.set_w_results(w("w_results").into());
    win.set_w_add_place(w("w_add_place").into());
    win.set_w_change_order(w("wa_change_order").into());
    win.set_w_swipe_note(w("wa_swipe_note").into());
    win.set_w_places(w("w_places").into());
    win.set_w_more_for(w("wa_more_for").into());
    win.set_w_places_note(w("wa_places_note").into());
    win.set_w_pick_map(w("w_pick_on_map").into());
    win.set_w_add(w("w_add").into());
    win.set_w_use(w("wa_use").into());
    win.set_w_copy_results(w("w_copy_results").into());
    win.set_w_done(w("w_done").into());
    win.set_confirm_cancel(w("cancel").into());
    win.set_qr_done(w("plenty_done").into());
    win.set_map_attribution(plenty_sync::tiles::OSM.attribution.into());
    win.set_icon_place(icon("place"));
    win.set_icon_mine(icon("my_location"));
    win.set_ss_title(w("plenty_core_screenshots_blocked_title").into());
    win.set_ss_body(fill("plenty_core_screenshots_blocked_body", &[&w("app_name")]).into());
    win.set_ss_question(fill("plenty_core_screenshots_allow_title", &[&w("app_name")]).into());
    win.set_ss_question_body(w("plenty_core_screenshots_allow_body").into());
    win.set_ss_allow(w("plenty_core_screenshots_allow").into());
    win.set_ss_keep_off(w("plenty_core_screenshots_keep_off").into());
    win.set_chips(strings(
        weather_logic::views::CHIPS.iter().map(|k| w(k)).collect(),
    ));
}

/// Shows whatever's on screen again (after a hook, a sync, coming back).
pub(crate) fn refresh_screen(win: &WeatherWindow, st: &mut Ui, phone: &dyn AppPhone) {
    match win.get_screen() {
        0 => tabs::show(win, st, phone),
        1 => settings::show(win, st, phone),
        3 => places::show_picker(win, st, phone),
        4 => places::show_places(win, st, phone),
        _ => {}
    }
}

fn wire(win: &WeatherWindow, st: &Rc<RefCell<Ui>>, phone: &Rc<dyn AppPhone>) {
    tabs::wire(win, st, phone);
    places::wire(win, st, phone);
    radar::wire(win, st, phone);
    settings::wire(win, st, phone);
    // a hook (a sync, the background check, a widget) changed something: show it
    {
        let w2 = win.as_weak();
        let st2 = st.clone();
        let phone2 = phone.clone();
        kept::on_hooked(Box::new(move || {
            let Some(win) = w2.upgrade() else { return };
            let Ok(mut s) = st2.try_borrow_mut() else {
                return;
            };
            if s.sync_now == SyncNow::Syncing {
                let problem = s.t().own.last_problem.clone();
                s.sync_now = match problem {
                    Some(p) => SyncNow::Failed(p),
                    None => SyncNow::Synced,
                };
            }
            tabs::reload(&mut s, phone2.as_ref());
            refresh_screen(&win, &mut s, phone2.as_ref());
        }));
    }
    // coming back to the app: the lock, My location, everything shown again
    {
        let w2 = win.as_weak();
        let st_life = st.clone();
        let phone2 = phone.clone();
        LIFE.with(|l| {
            *l.borrow_mut() = Some(Box::new(move |back| {
                let Some(win) = w2.upgrade() else { return };
                let now = now_ms();
                let Ok(mut s) = st_life.try_borrow_mut() else {
                    return;
                };
                if back {
                    let lock = s.t().lock.clone();
                    if !win.get_lock_shown() && lock.locks(now) {
                        open_lock(&win, plenty_ui::lock::Purpose::Open, &lock);
                        return;
                    }
                    if s.want_location {
                        s.want_location = false;
                        places::location_answered(&win, &mut s, phone2.as_ref());
                    }
                    if win.get_dialog() == 0 && win.get_menu() == 0 {
                        tabs::reload(&mut s, phone2.as_ref());
                        refresh_screen(&win, &mut s, phone2.as_ref());
                        if win.get_screen() == 0 {
                            tabs::refresh(&win, &mut s, phone2.as_ref(), false);
                            // My location follows the phone each time the app comes back (0.20.4's onResume)
                            s.mine_checked = false;
                            places::check_mine(&win, &mut s, phone2.as_ref());
                        }
                    }
                    drop(s);
                    opened_again(&win, &st_life, &phone2);
                } else if !win.get_lock_shown() {
                    let mut t = s.t();
                    t.lock.left(now);
                    t.save_app();
                }
            }));
        });
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::indexing_slicing)]
mod tests {
    #[test]
    fn every_icon_and_word_the_app_asks_for_exists() {
        for n in [
            "today",
            "hourly",
            "week",
            "radar",
            "alerts",
            "place",
            "my_location",
            "map",
            "link",
            "import",
            "tiles",
            "widget",
            "sources",
            "units",
            "check",
            "wx_sun",
            "wx_moon",
            "wx_cloud_sun",
            "wx_cloud_moon",
            "wx_cloud",
            "wx_fog",
            "wx_wind",
            "wx_showers",
            "wx_rain",
            "wx_storm",
            "wx_snow",
        ] {
            assert!(super::app_icon(n).is_some(), "{n}");
        }
        for k in [
            "wa_back",
            "wa_switch_place",
            "wa_empty_line",
            "wa_open",
            "wa_closed",
            "wa_play",
            "wa_pause",
            "wa_key_light",
            "wa_key_heavy",
            "wa_change_order",
            "wa_swipe_note",
            "wa_more_for",
            "wa_places_note",
            "wa_use",
            "wa_backup_where",
        ] {
            assert!(weather_logic::has_word(k), "{k}");
        }
    }
}
