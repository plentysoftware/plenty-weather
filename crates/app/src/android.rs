//! On Android: the app's start, the shell's hooks (background jobs, widgets, the today door, the family door) and
//! the phone's side of [`weather_logic::phone::Phone`] and [`crate::AppPhone`], all through Plenty Core's shell.

use std::path::PathBuf;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, OnceLock};

use plenty_shell::phone::Phone as ShellPhone;
use plenty_sync::{AppInfo, Client, SystemClock};
use weather_logic::phone::{ChannelSpec, Note, Phone};

use crate::kept;
use crate::WeatherWindow;

/// The app is on the screen now.
static OPEN: AtomicBool = AtomicBool::new(false);
/// Plenty Connect's client, made once.
static CLIENT: OnceLock<Option<Arc<Client>>> = OnceLock::new();

fn now() -> i64 {
    crate::now_ms()
}

/// The client: its details in a plenty-store in the app's own folder (`connect`), signing with the Keystore key
/// 0.20.4 made (`plenty-connect-weather`), the same install and phone group as 0.20.4, so a joined phone stays joined.
fn client(p: &ShellPhone) -> Option<Arc<Client>> {
    CLIENT
        .get_or_init(|| {
            let files = p.files()?;
            let store = Arc::new(plenty_store::Store::open(&files.join("connect")).ok()?);
            // 0.20.4's join details come across once (the takeover read them)
            let k = kept::kept(&Android(p));
            {
                let mut t = kept::lock(&k);
                if !t.old_connect.is_empty() {
                    let old = std::mem::take(&mut t.old_connect);
                    let n = plenty_sync::client::take_over(store.as_ref(), &old).unwrap_or(0);
                    t.save_app();
                    p.log(&format!("connect: took over {n} details"));
                }
            }
            let key = plenty_shell::android::KeystoreKey::for_phone(
                p,
                &plenty_shell::key_alias(weather_logic::APP),
            )
            .ok()?;
            let info = AppInfo {
                app: weather_logic::APP.into(),
                version: weather_logic::VERSION.into(),
                group: plenty_shell::phone::group(p),
                install: plenty_shell::phone::install(p),
            };
            Some(Arc::new(Client::new(
                info,
                Arc::new(plenty_sync::http::UreqHttp::new()),
                Arc::new(key),
                store,
                Arc::new(SystemClock),
            )))
        })
        .clone()
}

/// The shell's phone, as Weather's screens, hooks and threads ask of it.
#[derive(Clone, Copy)]
struct Android<'a>(&'a ShellPhone);

impl Phone for Android<'_> {
    fn now(&self) -> i64 {
        now()
    }
    fn zone(&self) -> String {
        use plenty_sync::calendar_bridge::Zone as _;
        plenty_shell::zone::PhoneZone::new(self.0).id()
    }
    fn files(&self) -> Option<PathBuf> {
        self.0.files()
    }
    fn cache(&self) -> Option<PathBuf> {
        self.0.cache()
    }
    fn country(&self) -> String {
        plenty_shell::phone::country(self.0).unwrap_or_else(|| "AU".into())
    }
    fn phone_24(&self) -> Option<bool> {
        Some(plenty_shell::phone::uses_24_hour(self.0))
    }
    fn locate(&self) -> Result<(f64, f64), String> {
        plenty_shell::location::find(self.0)
            .map(|p| (p.lat, p.lon))
            .map_err(|e| match e {
                plenty_shell::location::Problem::Off => weather_logic::w("w_location_off"),
                plenty_shell::location::Problem::NotAllowed => {
                    weather_logic::w("w_location_denied")
                }
                plenty_shell::location::Problem::NotFound => weather_logic::w("w_location_failed"),
            })
    }
    fn location_allowed(&self) -> bool {
        plenty_shell::location::allowed(self.0)
    }
    fn location_on(&self) -> bool {
        plenty_shell::location::on(self.0)
    }
    fn make_channel(&self, ch: &ChannelSpec) {
        use plenty_shell::notify::{self, Channel, Importance};
        let c = if ch.through_dnd {
            notify::through_dnd(&ch.id, &ch.name)
        } else {
            Channel::new(
                &ch.id,
                &ch.name,
                match ch.importance {
                    4 => Importance::High,
                    3 => Importance::Default,
                    _ => Importance::Low,
                },
            )
        };
        let _ = notify::make_channel(self.0, &c);
    }
    fn notify(&self, n: &Note) {
        let note = plenty_shell::notify::Note {
            id: n.id,
            channel: n.channel.clone(),
            title: n.title.clone(),
            text: n.text.clone(),
            actions: Vec::new(),
        };
        let opens: Vec<(&str, &str)> = n
            .buttons
            .iter()
            .map(|(a, b)| (a.as_str(), b.as_str()))
            .collect();
        let _ = plenty_shell::notify::show_at(self.0, &note, Some(&n.open), &opens);
    }
    fn cancel_note(&self, id: i32) {
        let _ = plenty_shell::notify::cancel(self.0, id);
    }
    fn notifications_allowed(&self) -> bool {
        plenty_shell::notify::allowed(self.0)
    }
    fn dnd_allowed(&self) -> bool {
        plenty_shell::notify::policy_access(self.0)
    }
    fn widgets_changed(&self) {
        let _ = plenty_shell::widget::refresh_all(self.0);
    }
    fn set_shortcuts(&self, list: &[(String, String, String, String)]) {
        let l: Vec<(&str, &str, &str, &str)> = list
            .iter()
            .map(|(a, b, c, d)| (a.as_str(), b.as_str(), c.as_str(), d.as_str()))
            .collect();
        let _ = plenty_shell::widget::set_shortcuts(self.0, &l);
    }
    fn run_job(&self, job: &str, network: bool) {
        let _ = plenty_shell::background::schedule(
            self.0,
            job,
            plenty_shell::background::When::Once(0),
            network,
        );
    }
    fn run_later(&self, job: &str, secs: i64) {
        let _ = plenty_shell::background::schedule(
            self.0,
            job,
            plenty_shell::background::When::Once(secs.max(0)),
            false,
        );
    }
    fn every(&self, job: &str, minutes: i64) {
        let name = if job == weather_logic::alerts::SYNC_JOB {
            format!("{job}_every")
        } else {
            job.to_string()
        };
        if minutes > 0 {
            let _ = plenty_shell::background::schedule(
                self.0,
                &name,
                plenty_shell::background::When::every(minutes),
                true,
            );
        } else {
            let _ = plenty_shell::background::cancel(self.0, &name);
        }
    }
    fn app_open(&self) -> bool {
        OPEN.load(Ordering::Relaxed)
    }
    fn log(&self, line: &str) {
        self.0.log(line);
    }
    fn secret(&self, name: &str) -> Option<String> {
        plenty_shell::secret::get(self.0, name)
    }
    fn keep_secret(&self, name: &str, value: Option<&str>) -> Result<(), String> {
        plenty_shell::secret::keep(self.0, name, value)
    }
}

fn backup_into(
    p: &ShellPhone,
    tree: &str,
    bytes: &[u8],
    name: &str,
    local: &str,
    keep: usize,
) -> Result<(), String> {
    use plenty_sync::phone::folder::Folder;
    let folder = plenty_shell::files::TreeFolder::new(p, tree);
    let password = plenty_shell::secret::backup_password(p);
    plenty_backup::schedule::run(
        bytes,
        "weather",
        name,
        local,
        password.as_deref(),
        keep,
        |n| folder.write(None, n),
        || {
            folder
                .list(None)
                .map(|l| l.into_iter().map(|f| f.name).collect())
        },
        |n| folder.remove(None, n),
    )
    .map(|_| ())
    .map_err(|e| e.to_string())
}

impl crate::AppPhone for Android<'static> {
    fn worker(&self) -> crate::Worker {
        Arc::new(*self)
    }
    fn open_link(&self, url: &str) {
        let _ = plenty_shell::files::open_link(self.0, url);
    }
    fn genuine(&self) -> Option<bool> {
        plenty_shell::privacy_round::genuine(self.0)
    }
    fn privacy_apply(
        &self,
        pieces: plenty_ui::privacy::Pieces,
        shared: &plenty_ui::shared::Shared,
    ) -> Option<String> {
        plenty_shell::privacy_round::start(self.0.files(), pieces);
        plenty_shell::privacy_round::apply(shared)
    }
    fn privacy_now(
        &self,
        pieces: plenty_ui::privacy::Pieces,
        genuine: Option<bool>,
        now: i64,
        offset: i64,
    ) -> plenty_ui::privacy::Privacy {
        plenty_shell::privacy_round::privacy(pieces, genuine, now, offset)
    }
    fn privacy_action(&self, id: &str) -> bool {
        plenty_shell::privacy_round::action(id)
    }
    fn join_host(
        &self,
        syncs: Vec<String>,
        join: Box<dyn Fn(plenty_sync::link::JoinLink, bool) -> Result<(), String>>,
    ) -> Option<Rc<dyn plenty_ui::join_start::Host>> {
        let p: &'static ShellPhone = self.0;
        Some(Rc::new(
            plenty_shell::join::ShellJoin::new(
                p,
                &weather_logic::w("app_name"),
                move || client(p).is_some_and(|c| c.is_joined() && !c.needs_rejoin()),
                join,
            )
            .with_syncs(syncs),
        ))
    }
    fn feedback_details(&self) -> String {
        let a = plenty_shell::crash::about(self.0);
        plenty_ui::feedback::details(
            &a.name,
            Some(&a.version),
            None,
            &a.android,
            a.api,
            &a.maker,
            &a.model,
        )
    }
    fn request_tile(&self, then: Box<dyn FnOnce(Option<bool>) + Send>) {
        use plenty_shell::widget::TileAnswer;
        let _ = plenty_shell::widget::request_tile(self.0, "", move |a| {
            then(match a {
                TileAnswer::Added | TileAnswer::AlreadyAdded => Some(true),
                TileAnswer::NotAdded => Some(false),
                TileAnswer::Unsupported | TileAnswer::Failed => None,
            })
        });
    }
    fn open_app(&self, package: &str) -> bool {
        matches!(
            plenty_shell::apps::open(self.0, package, None),
            Ok(plenty_shell::apps::Opened::App)
        )
    }
    fn new_opening(&self) -> Option<Option<String>> {
        plenty_shell::widget::took_new_intent(self.0).then(|| opened_place(self.0))
    }
    fn can_open(&self, url: &str) -> bool {
        plenty_shell::files::can_open(self.0, url)
    }
    fn open_system(&self, page: &str) {
        let _ = plenty_shell::files::open_system(self.0, page);
    }
    fn secure_screen(&self, on: bool) {
        let _ = plenty_shell::files::secure_screen(self.0, on);
    }
    fn watch_screenshots(&self) {
        let _ = plenty_shell::files::watch_screenshots(self.0);
    }
    fn screenshot_tried(&self) -> bool {
        plenty_shell::files::screenshot_tried(self.0)
    }
    fn can_notice_screenshots(&self) -> bool {
        plenty_shell::files::can_notice_screenshots(self.0)
    }
    fn android(&self) -> String {
        format!("API {}", plenty_shell::phone::sdk(self.0))
    }
    fn copy(&self, text: &str) {
        let _ = plenty_shell::files::copy_text(self.0, "Plenty Weather", text);
    }
    fn paste(&self) -> Option<String> {
        plenty_shell::files::paste_text(self.0)
    }
    fn share_text(&self, title: &str, words: &str) {
        let _ = plenty_shell::files::share_text(self.0, title, words);
    }
    fn share_file(&self, name: &str, mime: &str, bytes: &[u8]) -> Result<(), String> {
        let path = plenty_shell::files::shared_file(self.0, name)
            .ok_or_else(|| weather_logic::w("plenty_move_failed"))?;
        std::fs::write(&path, bytes).map_err(|_| weather_logic::w("plenty_move_failed"))?;
        plenty_shell::files::share_file(self.0, &path, mime, "Plenty Weather")
    }
    fn save_file(
        &self,
        name: &str,
        mime: &str,
        bytes: Vec<u8>,
        then: Box<dyn FnOnce(bool) + Send>,
    ) {
        let p = self.0;
        let pick = plenty_shell::files::Pick::Create(mime.into(), name.into());
        let _ = plenty_shell::files::pick(p, &pick, move |got| {
            then(
                got.is_some_and(|address| plenty_shell::files::write(p, &address, &bytes).is_ok()),
            );
        });
    }
    fn open_file(&self, then: crate::GotFile) {
        let p = self.0;
        let _ = plenty_shell::files::pick(
            p,
            &plenty_shell::files::Pick::Open("*/*".into()),
            move |got| {
                then(got.and_then(|address| plenty_shell::files::read(p, &address).ok()));
            },
        );
    }
    fn pick_folder(&self, then: crate::GotText) {
        let _ = plenty_shell::files::pick(self.0, &plenty_shell::files::Pick::Folder, then);
    }
    fn scan_code(&self, prompt: &str, then: crate::GotText) {
        let _ = plenty_shell::files::pick(
            self.0,
            &plenty_shell::files::Pick::Code(prompt.into()),
            then,
        );
    }
    fn ask_fingerprint(&self, then: Box<dyn FnOnce(i32) + Send>) {
        let title = plenty_ui::words::word("plenty_core_lock_fingerprint").to_string();
        let cancel = plenty_ui::words::word("cancel").to_string();
        let _ = plenty_shell::biometric::ask(self.0, &title, &cancel, move |a| {
            then(match a {
                plenty_shell::biometric::Answer::Yes => 1,
                plenty_shell::biometric::Answer::No => 0,
                plenty_shell::biometric::Answer::NotHere => -1,
            });
        });
    }
    fn ask(&self, permission: &str) {
        let p = match permission {
            "notifications" => plenty_shell::permission::NOTIFICATIONS,
            "camera" => plenty_shell::permission::CAMERA,
            "location" => plenty_shell::location::PERMISSION,
            _ => return,
        };
        let _ = plenty_shell::permission::ask(self.0, &[p]);
    }
    fn camera_allowed(&self) -> bool {
        plenty_shell::permission::has(self.0, plenty_shell::permission::CAMERA)
    }
    fn battery_restricted(&self) -> bool {
        plenty_shell::notify::battery_restricted(self.0)
    }
    fn pin_widget(&self) -> bool {
        plenty_shell::widget::can_pin(self.0)
            && plenty_shell::widget::request_pin(self.0, weather_logic::widgets::PROVIDER)
    }
    fn shared_in(&self) -> Option<String> {
        plenty_shell::widget::opened_link(self.0, "geo")
            .or_else(|| plenty_shell::widget::opened_text(self.0))
    }
    fn has_backup_password(&self) -> bool {
        plenty_shell::secret::has_backup_password(self.0)
    }
    fn set_backup_password(&self, password: Option<&str>) -> Result<(), String> {
        plenty_shell::secret::set_backup_password(self.0, password)
    }
    fn backup_into(
        &self,
        tree: &str,
        bytes: &[u8],
        name: &str,
        local: &str,
        keep: usize,
    ) -> Result<(), String> {
        backup_into(self.0, tree, bytes, name, local, keep)
    }
    fn nearby(&self) -> Option<(String, String)> {
        let host = plenty_shell::net::local_address(self.0)?.to_string();
        Some((host, plenty_shell::phone::package(self.0)?))
    }
    fn device_name(&self) -> String {
        plenty_shell::phone::device_name(self.0)
    }
    fn client(&self) -> Option<Arc<Client>> {
        client(self.0)
    }
    fn joined_here(&self) -> Option<(String, plenty_sync::family::Status)> {
        plenty_shell::family::joined_here(self.0)
    }
    fn code_from(&self, package: &str) -> Result<plenty_sync::link::JoinLink, String> {
        let answer = plenty_shell::family::ask(self.0, package, "code", None, None);
        plenty_sync::family::code_from(answer.as_ref())
    }
    fn sync_keep(&self) -> Option<Arc<plenty_sync::phone::keep::Keep>> {
        sync_keep(self.0)
    }
    fn other_sync(
        &self,
        listen_ms: i64,
        manual: bool,
        then: Box<dyn FnOnce(plenty_sync::phone::runner::Ran) + Send>,
    ) {
        let p = self.0;
        std::thread::spawn(move || then(other_sync_here(p, listen_ms, manual)));
    }
    fn pair(
        &self,
        scanned: Option<String>,
        show: Box<dyn Fn(String) + Send + Sync>,
        check: Box<dyn Fn(String, String) -> bool + Send + Sync>,
        stop: Arc<AtomicBool>,
        then: Box<dyn FnOnce(Result<String, plenty_sync::phone::runner::PairProblem>) + Send>,
    ) {
        use plenty_sync::phone::runner::{pair_scan, pair_show, PairProblem};
        let p = self.0;
        std::thread::spawn(move || {
            let (Some(keep), Ok(wifi)) = (sync_keep(p), plenty_shell::nearby::Wifi::new(p)) else {
                then(Err(PairProblem::NoWifi));
                return;
            };
            let name = plenty_shell::phone::device_name(p);
            let ask = |n: &str, c: &str| check(n.to_string(), c.to_string());
            let r = match scanned {
                Some(text) => pair_scan(&keep, weather_logic::APP, &name, &wifi, &text, &ask, &now),
                None => pair_show(
                    &keep,
                    weather_logic::APP,
                    &name,
                    &wifi,
                    &|l| show(l.to_string()),
                    &ask,
                    &stop,
                    &now,
                ),
            };
            then(r);
        });
    }
    fn pair_offers(
        &self,
        mine: Vec<String>,
        then: Box<dyn FnOnce(Vec<plenty_sync::family::PairOffer>) + Send>,
    ) {
        let p = self.0;
        std::thread::spawn(move || then(plenty_shell::family::pair_offers(p, &mine)));
    }
    fn pair_used_by(&self, id: String, then: Box<dyn FnOnce(Vec<String>) + Send>) {
        let p = self.0;
        std::thread::spawn(move || then(plenty_shell::family::pair_used_by(p, &id)));
    }
    fn unpair_everywhere(&self, id: String) {
        let p = self.0;
        std::thread::spawn(move || plenty_shell::family::unpair_everywhere(p, &id));
    }
    fn app_label(&self, package: &str) -> Option<String> {
        plenty_shell::family::app_label(self.0, package)
    }
}

/// Sync with another device's place (0.20.4's `<no-backup>/plenty_sync`, where its pairings are), made once, 0.20.4's
/// status taken over the first time.
fn sync_keep(p: &ShellPhone) -> Option<Arc<plenty_sync::phone::keep::Keep>> {
    static KEEP: OnceLock<Arc<plenty_sync::phone::keep::Keep>> = OnceLock::new();
    if let Some(k) = KEEP.get() {
        return Some(k.clone());
    }
    let dir = p.no_backup()?.join("plenty_sync");
    let sealer = plenty_shell::secret::KeystoreSealer::sync(p).ok()?;
    let keep = plenty_sync::phone::keep::Keep::new(dir, Box::new(sealer));
    if !keep.has_status() {
        let xml = p
            .files()
            .and_then(|f| {
                f.parent()
                    .map(|d| d.join("shared_prefs/plenty_connect_othersync.xml"))
            })
            .and_then(|f| std::fs::read_to_string(f).ok());
        let prefs: serde_json::Map<String, serde_json::Value> = xml
            .and_then(|x| plenty_store::takeover::read_prefs(&x).ok())
            .map(|m| m.iter().map(|(k, v)| (k.clone(), v.plain())).collect())
            .unwrap_or_default();
        keep.take_over(&prefs);
    }
    Some(KEEP.get_or_init(|| Arc::new(keep)).clone())
}

/// One sync with the paired devices, here and now: Weather's places and settings (What this app sends honoured), not
/// while the phone is joined to Plenty Connect (which keeps them in step then). The folder is Weather's own round.
fn other_sync_here(
    p: &ShellPhone,
    listen_ms: i64,
    manual: bool,
) -> plenty_sync::phone::runner::Ran {
    use plenty_sync::phone::runner::{self, App, Ran};
    if client(p).is_some_and(|c| c.is_joined()) {
        return Ran {
            changed: 0,
            problem: manual.then(|| weather_logic::w("wa_pair_joined")),
        };
    }
    let Some(keep) = sync_keep(p) else {
        return Ran::default();
    };
    if keep.pairs(now()).is_empty() && keep.unpaired(now()).is_empty() {
        return Ran::default();
    }
    let Ok(wifi) = plenty_shell::nearby::Wifi::new(p) else {
        return Ran {
            changed: 0,
            problem: manual.then(|| weather_logic::w("plenty_sync_no_wifi")),
        };
    };
    let store = weather_logic::devices::WeatherRecords {
        kept: kept::kept(&Android(p)),
    };
    let name = plenty_shell::phone::device_name(p);
    let app = App {
        app: weather_logic::APP,
        name: &name,
        collections: vec![weather::sync::COLLECTION.to_string()],
        store: &store,
        phone: true,
        folder: false,
        files: false,
    };
    let open = |_: &str| -> Option<Box<dyn plenty_sync::phone::folder::Folder>> { None };
    let ran = runner::run(&keep, &app, &wifi, &open, &|| None, listen_ms, manual, &now);
    if ran.changed > 0 {
        Android(p).widgets_changed();
        kept::refresh_ui();
    }
    ran
}

/// The sync folder's round, through Android's folder.
fn folder_round(p: &ShellPhone, k: &Arc<std::sync::Mutex<weather_logic::keep::Kept>>) {
    let Some(tree) = kept::lock(k).own.sync_folder.clone() else {
        return;
    };
    let folder = plenty_shell::files::TreeFolder::new(p, &tree);
    let me: String = plenty_shell::phone::install(p)
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
        .take(40)
        .collect();
    let me = if me.len() < 8 {
        format!("weather-{me:0>8}")
    } else {
        me
    };
    let r = weather_logic::devices::folder_round(
        k,
        &folder,
        &me,
        &plenty_shell::phone::device_name(p),
        now(),
    );
    let mut t = kept::lock(k);
    match r {
        Ok(_) => {
            t.own.folder_last = now();
            t.own.folder_problem = None;
        }
        Err(e) => t.own.folder_problem = Some(e),
    }
    t.save();
}

/// Weather's background jobs: the warnings check, the widgets' update, and a sync (Plenty Connect, the folder, a
/// backup when one is due).
fn background_hook(job: &str, p: &ShellPhone) -> bool {
    let sp = p;
    let phone = Android(p);
    let k = kept::kept(&phone);
    // offline mode, the proxy and What this app sent hold for a job run without the app open too
    plenty_shell::privacy_round::start(p.files(), weather_logic::pages::pieces());
    let _ = plenty_shell::privacy_round::apply(&kept::lock(&k).shared);
    if job == weather_logic::alerts::JOB {
        weather_logic::alerts::check(&phone, &k);
    } else if job == weather_logic::alerts::WIDGETS_JOB {
        weather_logic::alerts::widgets(&phone, &k);
    } else if job == weather_logic::devices::JOB {
        // the paired devices, then the next one at the next whole interval
        let _ = other_sync_here(p, plenty_sync::phone::runner::BACKGROUND_MS, false);
        let joined = client(sp).is_some_and(|c| c.is_joined());
        let minutes = kept::lock(&k).own.sync_minutes;
        if !joined && sync_keep(p).is_some_and(|keep| !keep.pairs(now()).is_empty()) {
            phone.run_later(
                weather_logic::devices::JOB,
                weather_logic::devices::next_in(now(), minutes),
            );
        }
    } else if job.starts_with(weather_logic::alerts::SYNC_JOB) {
        let c = client(sp);
        let joined = c.as_ref().is_some_and(|c| c.is_joined());
        if let Some(c) = c.filter(|c| c.is_joined()) {
            kept::sync(&phone, &c, &k);
        }
        folder_round(p, &k);
        if weather_logic::data::due(&kept::lock(&k), joined, now()) {
            let _ = crate::back_up(
                &phone,
                client(sp),
                &|t, b, n, l, keep| backup_into(p, t, b, n, l, keep),
                &k,
            );
        }
    }
    kept::refresh_ui();
    true
}

/// Buttons on Weather's notifications open the app straight away; none come back here.
fn notification_hook(_action: &str, _note: i32, _p: &ShellPhone) {}

/// The widgets.
fn widget_hook(
    widget: i32,
    _tap: Option<&str>,
    p: &ShellPhone,
) -> Option<plenty_shell::widget::WidgetView> {
    let phone = Android(p);
    let k = kept::kept(&phone);
    let region = {
        let t = kept::lock(&k);
        weather_logic::views::region(&t, &phone.country(), phone.phone_24())
    };
    let mut t = kept::lock(&k);
    let had = t.widgets.contains_key(&i64::from(widget));
    let v = weather_logic::widgets::view(&mut t, i64::from(widget), &region, now());
    if !had {
        t.save_app();
        weather_logic::alerts::schedule(&phone, &t);
    }
    Some(v)
}

/// The today door Plenty Clock reads.
fn table_hook(path: &str, p: &ShellPhone) -> Option<plenty_shell::table::Table> {
    let phone = Android(p);
    let k = kept::kept(&phone);
    let t = kept::lock(&k);
    let region = weather_logic::views::region(&t, &phone.country(), phone.phone_24());
    weather_logic::door::table(&t, path, region.fahrenheit(), now())
}

/// Weather's family door: other Plenty apps here ask whether it's joined, ask it to sync, for a join code, to join
/// or leave.
struct WeatherDoor<'a>(&'a ShellPhone);

impl plenty_sync::family::Door for WeatherDoor<'_> {
    fn status(&self) -> plenty_sync::family::Status {
        let c = client(self.0);
        let k = kept::kept(&Android(self.0));
        let t = kept::lock(&k);
        plenty_sync::family::Status {
            joined: c.as_ref().is_some_and(|c| c.is_joined()),
            server: c.as_ref().and_then(|c| c.server_id()),
            house: c.as_ref().and_then(|c| c.server_name()),
            person: c.as_ref().and_then(|c| c.person_name()),
            device: c.as_ref().and_then(|c| c.device_name()),
            last_sync: t.own.last_sync,
            problem: t.own.last_problem.clone(),
            can: Vec::new(),
            group: plenty_shell::phone::group(self.0),
        }
    }
    fn can_sync_now(&self) -> bool {
        true
    }
    fn sync(&self, resync: bool) {
        if resync {
            let k = kept::kept(&Android(self.0));
            kept::lock(&k).own.since = 0;
        }
        Android(self.0).run_job(weather_logic::alerts::SYNC_JOB, true);
    }
    fn code(&self, app: &str) -> Result<Option<String>, String> {
        let c = client(self.0).ok_or_else(|| "not joined".to_string())?;
        let codes = c.join_codes(&[app]).map_err(|e| e.message)?;
        Ok(codes.into_iter().find(|(a, _)| a == app).map(|(_, l)| l))
    }
    fn join(
        &self,
        link: &plenty_sync::link::JoinLink,
        device: &str,
        interval: Option<i32>,
    ) -> Result<(), String> {
        let c = client(self.0).ok_or_else(|| "no client".to_string())?;
        let name = if device.is_empty() {
            plenty_shell::phone::device_name(self.0)
        } else {
            device.to_string()
        };
        c.join(link, &name, None).map_err(|e| e.message)?;
        if let Some(m) = interval {
            self.interval(m);
        }
        Android(self.0).run_job(weather_logic::alerts::SYNC_JOB, true);
        Ok(())
    }
    fn leave(&self) {
        if let Some(c) = client(self.0) {
            let _ = c.leave(false);
        }
        let k = kept::kept(&Android(self.0));
        let mut t = kept::lock(&k);
        weather_logic::connect::left(&mut t);
        t.save();
        kept::refresh_ui();
    }
    fn pairings(&self) -> Vec<plenty_sync::family::Pairing> {
        sync_keep(self.0)
            .map(|k| plenty_sync::phone::runner::pairings(&k, now()))
            .unwrap_or_default()
    }
    fn unpair(&self, id: &str) -> bool {
        sync_keep(self.0)
            .and_then(|k| k.remove_pair(id, true, now()))
            .is_some()
    }
    fn interval(&self, minutes: i32) {
        let k = kept::kept(&Android(self.0));
        let mut t = kept::lock(&k);
        t.own.sync_minutes = i64::from(minutes);
        t.save_app();
        Android(self.0).every(weather_logic::alerts::SYNC_JOB, i64::from(minutes));
    }
}

fn door_hook(p: &ShellPhone) -> Option<Box<dyn plenty_sync::family::Door + '_>> {
    Some(Box::new(WeatherDoor(p)))
}

// The name android-activity's NativeActivity looks for (reviewed: it only starts the app).
/// Where the app was asked to open: 0.20.4's widgets and notifications open with the extras `tab` and `place`.
fn opened_place(phone: &ShellPhone) -> Option<String> {
    if plenty_shell::widget::opened_action(phone).as_deref()
        == Some(plenty_shell::widget::SETTINGS_ACTION)
    {
        return Some(crate::SETTINGS_PLACE.to_string());
    }
    plenty_shell::widget::opened_at(phone, &[]).or_else(|| {
        let tab = plenty_shell::widget::opened_at(phone, &["tab"]);
        let place =
            plenty_shell::widget::opened_at(phone, &["place"]).filter(|p| Some(p) != tab.as_ref());
        match (tab, place) {
            (Some(t), Some(p)) => Some(format!("{t}:{p}")),
            (Some(t), None) => Some(t),
            (None, Some(p)) => Some(format!("today:{p}")),
            (None, None) => None,
        }
    })
}

#[allow(unsafe_code)]
#[no_mangle]
fn android_main(app: slint::android::AndroidApp) {
    let app2 = app.clone();
    let listened = slint::android::init_with_event_listener(app, |e| {
        use slint::android::android_activity::{MainEvent, PollEvent};
        match e {
            PollEvent::Main(MainEvent::Stop) => {
                OPEN.store(false, Ordering::Relaxed);
                crate::lifecycle(false)
            }
            PollEvent::Main(MainEvent::Start) | PollEvent::Main(MainEvent::Resume { .. }) => {
                OPEN.store(true, Ordering::Relaxed);
                crate::lifecycle(true)
            }
            _ => {}
        }
    });
    if listened.is_err() {
        return;
    }
    // the process's phone, given this screen's handle (Android may start the screen again in the same process)
    let Ok(phone) = ShellPhone::kept(&app2) else {
        return;
    };
    OPEN.store(true, Ordering::Relaxed);
    let opened = opened_place(phone);
    if let Ok(w) = WeatherWindow::new() {
        crate::run(&w, Rc::new(Android(phone)), opened);
        let _ = slint::ComponentHandle::run(&w);
    }
}

plenty_shell::app_hooks! {
    background: background_hook,
    door: door_hook,
    notification: notification_hook,
    widget: widget_hook,
    table: table_hook,
}
