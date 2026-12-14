//! One round with Plenty Connect (0.20.4's `WeatherSync.syncOnce`): the collection `weather`, always private, two
//! records of yours: `<personId>.places` and `<personId>.settings`, the newest change winning. First what changed on
//! your other devices (newer than this phone's copy, or a new phone with nothing of its own) is taken; then what
//! changed here since it was last sent goes. The weather itself never goes. What this app sends filters both ways.
//! The network is reached only through [`Server`], with the kept state locked only between calls.

use std::sync::{Mutex, MutexGuard};

use serde_json::Value;
use weather::sync::{self as rules, SendKind, KIND_PLACES, KIND_SETTINGS};

use crate::keep::Kept;
use crate::phone::Phone;

/// The server, as a round needs it (plenty-sync's `Client` on the phone, a fake in tests).
pub trait Server {
    /// `GET /api/v1/hello`.
    fn hello(&self) -> Result<Value, String>;
    /// A signed call.
    fn call(&self, method: &str, path: &str, body: Option<&Value>) -> Result<Value, String>;
    /// Your person id.
    fn person(&self) -> Option<String>;
}

fn lock(kept: &Mutex<Kept>) -> MutexGuard<'_, Kept> {
    kept.lock().unwrap_or_else(|e| e.into_inner())
}

/// Takes the look part of a settings record (the shared settings people choose; screenshots and the lock stay this
/// phone's). Gives how many changed.
pub fn take_look(k: &mut Kept, look: &serde_json::Map<String, Value>) -> usize {
    let prefs = look
        .get("Prefs")
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_else(|| look.clone());
    let mut n = 0;
    for (key, val) in &prefs {
        if key == "plenty_secure_screen" || key == "plenty_screenshots_asked" {
            continue;
        }
        let value = match val {
            Value::Bool(b) => plenty_ui::settings::Value::Bool(*b),
            Value::Number(x) => plenty_ui::settings::Value::Int(x.as_i64().unwrap_or(0)),
            Value::String(s) => plenty_ui::settings::Value::Text(s.clone()),
            _ => continue,
        };
        if k.shared.set(key, &value) {
            n += 1;
        }
    }
    n
}

/// A record from elsewhere (Plenty Connect, another device, a folder): taken when it's newer than this phone's
/// copy. True when something here changed.
pub fn take_record(k: &mut Kept, kind: &str, data: &Value, rev: i64) -> bool {
    let theirs = data.get("changed").and_then(Value::as_i64).unwrap_or(0);
    let allowed = SendKind::of(kind).is_some_and(|sk| k.own.sends.is_on(sk));
    match kind {
        KIND_PLACES => {
            if !k.own.places_marks.should_take(theirs) {
                k.own.places_marks.rev = rev.max(k.own.places_marks.rev);
                return false;
            }
            if allowed {
                if let Some((list, gone)) = rules::apply_places(&k.places, data) {
                    let showing = k.place().map(|p| p.id.clone());
                    k.places = list;
                    for g in gone {
                        k.forget_raw(&g);
                    }
                    match showing {
                        Some(s) if k.show_id(&s) => {}
                        _ => k.show(0),
                    }
                }
            }
            k.own.places_marks.took(theirs, rev);
            allowed
        }
        KIND_SETTINGS => {
            if !k.own.settings_marks.should_take(theirs) {
                k.own.settings_marks.rev = rev.max(k.own.settings_marks.rev);
                return false;
            }
            if allowed {
                let mut settings = k.settings.clone();
                let mut radar = k.radar.clone();
                let (look, _) = rules::apply_settings(&mut settings, &mut radar, data);
                k.settings = settings;
                k.radar = radar;
                if let Some(l) = look {
                    take_look(k, &l);
                }
                // settings that just came aren't sent straight back
                k.own.settings_sig = rules::settings_signature(&k.settings_record(0));
            }
            k.own.settings_marks.took(theirs, rev);
            allowed
        }
        _ => false,
    }
}

/// What a round did.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Round {
    /// Something here changed (the screen and widgets are shown again).
    pub changed: bool,
    /// The server didn't keep something, in words.
    pub problem: Option<String>,
}

/// One whole round. The caller notes when it finished and saves.
pub fn round(phone: &dyn Phone, server: &dyn Server, kept: &Mutex<Kept>) -> Result<Round, String> {
    if !rules::server_has_weather(&server.hello()?) {
        return Err(rules::needs_update_words());
    }
    let me = server
        .person()
        .ok_or_else(|| crate::w("plenty_connect_not_joined"))?;
    let mut r = Round::default();
    {
        let mut k = lock(kept);
        k.own.person = Some(me.clone());
        if !k.own.sends.places && !k.own.sends.settings {
            return Ok(r);
        }
    }
    // 1. what changed on your other devices
    let mut since = lock(kept).own.since;
    loop {
        let answer = server.call(
            "GET",
            &format!(
                "/api/v1/sync?c={}&since={since}&limit=500",
                rules::COLLECTION
            ),
            None,
        )?;
        let changes = answer
            .get("changes")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        let until = answer.get("until").and_then(Value::as_i64).unwrap_or(since);
        let more = answer.get("more").and_then(Value::as_bool) == Some(true) && until > since;
        let mut k = lock(kept);
        for ch in &changes {
            let id = ch.get("id").and_then(Value::as_str).unwrap_or_default();
            let owner = ch.get("owner").and_then(Value::as_str);
            if owner.is_some_and(|o| o != me) {
                continue;
            }
            let Some(kind) = rules::kind_of_id(&me, id) else {
                continue;
            };
            let rev = ch.get("rev").and_then(Value::as_i64).unwrap_or(0);
            let deleted = ch.get("deleted").and_then(Value::as_bool) == Some(true);
            match ch.get("data").filter(|d| d.is_object() && !deleted) {
                Some(data) => r.changed |= take_record(&mut k, kind, data, rev),
                None => {
                    if kind == KIND_PLACES {
                        k.own.places_marks.rev = rev;
                    } else {
                        k.own.settings_marks.rev = rev;
                    }
                }
            }
        }
        k.own.since = until;
        if r.changed {
            k.save();
        }
        since = until;
        if !more {
            break;
        }
    }
    // 2. what changed here since it was last sent
    let out: Vec<(&str, Value, i64)> = {
        let k = lock(kept);
        let mut out = Vec::new();
        if k.own.sends.places && k.own.places_marks.should_send() {
            let c = k.own.places_marks.changed;
            out.push((KIND_PLACES, rules::places_record(&k.places, c), c));
        }
        if k.own.sends.settings && k.own.settings_marks.should_send() {
            let c = k.own.settings_marks.changed;
            out.push((KIND_SETTINGS, k.settings_record(c), c));
        }
        out
    };
    if out.is_empty() {
        return Ok(r);
    }
    let body = {
        let k = lock(kept);
        rules::push_body(
            out.iter()
                .map(|(kind, data, _)| {
                    let rev = if *kind == KIND_PLACES {
                        k.own.places_marks.rev
                    } else {
                        k.own.settings_marks.rev
                    };
                    rules::change(&me, kind, rev, data)
                })
                .collect(),
        )
    };
    let answer = server.call("POST", "/api/v1/sync", Some(&body))?;
    let results = answer
        .get("results")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let mut k = lock(kept);
    for (res, (kind, data, changed)) in results.iter().zip(out.iter()) {
        if res.get("ok").and_then(Value::as_bool) == Some(true) {
            let rev = res.get("rev").and_then(Value::as_i64).unwrap_or(0);
            if *kind == KIND_PLACES {
                k.own.places_marks.sent_ok(*changed, rev);
            } else {
                k.own.settings_marks.sent_ok(*changed, rev);
                k.own.settings_sig = rules::settings_signature(data);
            }
        } else if r.problem.is_none() {
            r.problem = Some(
                res.get("message")
                    .and_then(Value::as_str)
                    .filter(|m| !m.trim().is_empty())
                    .map(str::to_string)
                    .unwrap_or_else(|| {
                        rules::refused_words(res.get("error").and_then(Value::as_str))
                    }),
            );
        }
    }
    k.save_app();
    let _ = phone;
    Ok(r)
}

/// After leaving the server: start again from nothing next time (the last change here stays).
pub fn left(k: &mut Kept) {
    k.own.places_marks.forget();
    k.own.settings_marks.forget();
    k.own.since = 0;
    k.own.person = None;
    k.own.last_sync = 0;
    k.own.last_problem = None;
}

/// A switch under What this app sends: one turned back on starts the next sync from the beginning.
pub fn set_sends(k: &mut Kept, kind: &str, on: bool) {
    let Some(sk) = SendKind::of(kind) else { return };
    let was = k.own.sends.is_on(sk);
    k.own.sends.set(sk, on);
    if on && !was {
        k.own.since = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fake::{Fake, MONDAY};
    use serde_json::json;
    use std::cell::RefCell;
    use weather::place::Place;

    /// A server that keeps records in memory.
    struct Mem {
        records: RefCell<Vec<Value>>,
        hello: Value,
    }

    impl Server for Mem {
        fn hello(&self) -> Result<Value, String> {
            Ok(self.hello.clone())
        }
        fn call(&self, method: &str, _path: &str, body: Option<&Value>) -> Result<Value, String> {
            if method == "GET" {
                return Ok(
                    json!({"changes": self.records.borrow().clone(), "until": 9, "more": false}),
                );
            }
            let mut results = Vec::new();
            for ch in body
                .and_then(|b| b.get("changes"))
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default()
            {
                let mut recs = self.records.borrow_mut();
                let id = ch.get("id").cloned().unwrap_or_default();
                recs.retain(|r| r.get("id") != Some(&id));
                assert_eq!(ch.get("share"), Some(&json!("private")));
                recs.push(json!({"id": id, "owner": "me1", "rev": 3, "data": ch.get("data")}));
                results.push(json!({"ok": true, "rev": 3}));
            }
            Ok(json!({"results": results}))
        }
        fn person(&self) -> Option<String> {
            Some("me1".into())
        }
    }

    fn server() -> Mem {
        Mem {
            records: RefCell::new(Vec::new()),
            hello: json!({"collections": ["weather", "todo"]}),
        }
    }

    #[test]
    fn two_phones_share_places_and_settings_never_the_key() {
        let f = Fake::new();
        let s = server();
        let mut a = Kept::default();
        let mut mine = Place::new("mine", "My location", "", -19.25, 146.79);
        mine.mine = true;
        a.places.push(mine);
        a.places
            .push(Place::new("c", "Cairns", "QLD", -16.92, 145.77));
        a.places_changed(MONDAY);
        a.settings.set("unit_wind", &json!("kn")).unwrap();
        a.settings.set("om_key", &json!("secret")).unwrap();
        a.settings_changed(MONDAY);
        let a = Mutex::new(a);
        let r = round(&f, &s, &a).unwrap();
        assert!(r.problem.is_none());
        let sent = s
            .records
            .borrow()
            .iter()
            .map(|r| r.to_string())
            .collect::<String>();
        assert!(!sent.contains("secret"), "the key never goes");
        assert!(!sent.contains("My location"), "My location never goes");
        assert!(!a.lock().unwrap().own.places_marks.should_send());
        // a second phone takes both
        let b = Mutex::new(Kept::default());
        let r = round(&f, &s, &b).unwrap();
        assert!(r.changed);
        let bk = b.lock().unwrap();
        assert_eq!(bk.places.len(), 1);
        assert_eq!(bk.settings.text("unit_wind"), "kn");
        assert!(
            !bk.own.settings_marks.should_send(),
            "not sent straight back"
        );
    }

    #[test]
    fn an_old_server_is_told_in_words() {
        let f = Fake::new();
        let mut s = server();
        s.hello = json!({"collections": ["todo"]});
        let k = Mutex::new(Kept::default());
        assert_eq!(round(&f, &s, &k), Err(rules::needs_update_words()));
    }

    #[test]
    fn a_switch_turned_back_on_starts_again() {
        let mut k = Kept::default();
        k.own.since = 50;
        set_sends(&mut k, "places", false);
        set_sends(&mut k, "places", true);
        assert_eq!(k.own.since, 0);
        left(&mut k);
        assert!(k.own.person.is_none());
    }
}
