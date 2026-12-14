//! What's kept, once for the whole process: the screens, notification buttons, the widgets, the today door and the
//! background jobs all share one copy behind a lock, so a change in one is never lost to another. A hook that
//! changes something asks the open screen (if any) to show it again.

use std::cell::RefCell;
use std::sync::{Arc, Mutex, MutexGuard, OnceLock};

use plenty_sync::Client;
use serde_json::Value;
use weather_logic::connect::{self, Server};
use weather_logic::keep::Kept;
use weather_logic::phone::Phone;

static KEPT: OnceLock<Arc<Mutex<Kept>>> = OnceLock::new();

/// The process's copy of what's kept, opened (and taken over from 0.20.4, the key sealed) the first time.
pub fn kept(phone: &dyn Phone) -> Arc<Mutex<Kept>> {
    KEPT.get_or_init(|| Arc::new(Mutex::new(Kept::open_on(phone))))
        .clone()
}

/// Locks it (a lock poisoned by a crash elsewhere is still used: what's in it is whole).
pub fn lock(k: &Mutex<Kept>) -> MutexGuard<'_, Kept> {
    k.lock().unwrap_or_else(|e| e.into_inner())
}

thread_local! {
    static HOOKED: RefCell<Option<Box<dyn Fn()>>> = const { RefCell::new(None) };
}

/// The open screen's way of showing what a hook changed (set by `run`).
pub fn on_hooked(f: Box<dyn Fn()>) {
    HOOKED.with(|h| *h.borrow_mut() = Some(f));
}

/// Something changed away from the screen: show it again, if the app is open.
pub fn refresh_ui() {
    let _ = slint::invoke_from_event_loop(|| {
        HOOKED.with(|h| {
            if let Some(f) = h.borrow().as_ref() {
                f();
            }
        });
    });
}

/// plenty-sync's client as a round's server.
pub struct ClientServer<'a>(pub &'a Client);

impl Server for ClientServer<'_> {
    fn hello(&self) -> Result<Value, String> {
        self.0.hello().map_err(|e| e.message)
    }
    fn call(&self, method: &str, path: &str, body: Option<&Value>) -> Result<Value, String> {
        self.0.call(method, path, body).map_err(|e| e.message)
    }
    fn person(&self) -> Option<String> {
        self.0.person_id()
    }
}

/// One whole sync with Plenty Connect: the round, then saved, the widgets drawn again. Returns the problem in
/// words, if any.
pub fn sync(phone: &dyn Phone, client: &Client, k: &Arc<Mutex<Kept>>) -> Option<String> {
    if !client.is_joined() {
        return None;
    }
    let result = connect::round(phone, &ClientServer(client), k);
    let mut t = lock(k);
    let problem = match result {
        Ok(r) => {
            t.own.last_sync = phone.now();
            r.problem
        }
        Err(e) => Some(e),
    };
    t.own.last_problem = problem.clone();
    t.save();
    drop(t);
    phone.widgets_changed();
    problem
}
