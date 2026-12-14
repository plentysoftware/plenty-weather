//! A phone for tests: a fixed clock in Brisbane, answers by address, and a record of what was asked.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::path::PathBuf;

use crate::phone::{ChannelSpec, FtpConn, Note, Phone};

/// Monday 14 December 2026, 9:30 am in Brisbane (UTC+10), in ms.
pub const MONDAY: i64 = 1_797_204_600_000;

/// The fake phone.
pub struct Fake {
    /// Now.
    pub now: Cell<i64>,
    /// The files folder, if any.
    pub files: Option<PathBuf>,
    /// The cache folder, if any.
    pub cache: Option<PathBuf>,
    /// Answers by the start of an address (the longest that matches wins).
    pub answers: RefCell<Vec<(String, Result<String, String>)>>,
    /// Addresses asked.
    pub asked: RefCell<Vec<String>>,
    /// The FTP server's files (folder/name, bytes).
    pub ftp_files: RefCell<HashMap<String, Vec<u8>>>,
    /// Where the phone is.
    pub at: Cell<Option<(f64, f64)>>,
    /// Channels made.
    pub channels: RefCell<Vec<ChannelSpec>>,
    /// Notifications shown.
    pub notes: RefCell<Vec<Note>>,
    /// Jobs asked for.
    pub jobs: RefCell<Vec<String>>,
    /// Times the widgets were drawn again.
    pub widgets: Cell<u32>,
    /// Sealed secrets.
    pub secrets: RefCell<HashMap<String, String>>,
}

impl Default for Fake {
    fn default() -> Self {
        Fake::new()
    }
}

impl Fake {
    /// A phone at [`MONDAY`].
    pub fn new() -> Fake {
        Fake {
            now: Cell::new(MONDAY),
            files: None,
            cache: None,
            answers: RefCell::new(Vec::new()),
            asked: RefCell::new(Vec::new()),
            ftp_files: RefCell::new(HashMap::new()),
            at: Cell::new(None),
            channels: RefCell::new(Vec::new()),
            notes: RefCell::new(Vec::new()),
            jobs: RefCell::new(Vec::new()),
            widgets: Cell::new(0),
            secrets: RefCell::new(HashMap::new()),
        }
    }

    /// Answers addresses starting with `start` with `text`.
    pub fn answer(&self, start: &str, text: &str) {
        self.answers
            .borrow_mut()
            .push((start.into(), Ok(text.into())));
    }

    /// Fails addresses starting with `start`.
    pub fn fail(&self, start: &str) {
        self.answers
            .borrow_mut()
            .push((start.into(), Err("Couldn't reach it.".into())));
    }
}

/// A saved answer from the engine's test vectors.
pub fn vector(name: &str) -> String {
    let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../weather/tests/vectors")
        .join(name);
    std::fs::read_to_string(p).unwrap_or_default()
}

/// A saved file from the engine's test vectors, as bytes.
pub fn vector_bytes(name: &str) -> Vec<u8> {
    let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../weather/tests/vectors")
        .join(name);
    std::fs::read(p).unwrap_or_default()
}

struct FakeFtp {
    files: HashMap<String, Vec<u8>>,
    dir: String,
}

impl FtpConn for FakeFtp {
    fn cwd(&mut self, dir: &str) -> Result<(), String> {
        self.dir = dir.into();
        Ok(())
    }
    fn list(&mut self, pattern: &str) -> Result<Vec<String>, String> {
        let start = pattern.trim_end_matches('*');
        let mut v: Vec<String> = self
            .files
            .keys()
            .filter_map(|k| k.strip_prefix(&format!("{}/", self.dir)))
            .filter(|n| n.starts_with(start))
            .map(str::to_string)
            .collect();
        v.sort();
        Ok(v)
    }
    fn get(&mut self, name: &str) -> Result<Vec<u8>, String> {
        self.files
            .get(&format!("{}/{name}", self.dir))
            .cloned()
            .ok_or_else(|| "550 No such file".into())
    }
}

impl Phone for Fake {
    fn now(&self) -> i64 {
        self.now.get()
    }
    fn zone(&self) -> String {
        "Australia/Brisbane".into()
    }
    fn files(&self) -> Option<PathBuf> {
        self.files.clone()
    }
    fn cache(&self) -> Option<PathBuf> {
        self.cache.clone()
    }
    fn fetch(&self, url: &str) -> Result<String, String> {
        self.asked.borrow_mut().push(url.into());
        let a = self.answers.borrow();
        a.iter()
            .filter(|(s, _)| url.starts_with(s.as_str()))
            .max_by_key(|(s, _)| s.len())
            .map(|(_, r)| r.clone())
            .unwrap_or_else(|| Err("Couldn't reach it.".into()))
    }
    fn fetch_nominatim(&self, url: &str) -> Result<String, String> {
        self.fetch(url)
    }
    fn fetch_all(
        &self,
        urls: &[String],
        answered: &(dyn Fn(usize) + Sync),
    ) -> Vec<Result<String, String>> {
        urls.iter()
            .enumerate()
            .map(|(i, u)| {
                let r = self.fetch(u);
                answered(i + 1);
                r
            })
            .collect()
    }
    fn ftp(&self) -> Result<Box<dyn FtpConn>, String> {
        Ok(Box::new(FakeFtp {
            files: self.ftp_files.borrow().clone(),
            dir: String::new(),
        }))
    }
    fn locate(&self) -> Result<(f64, f64), String> {
        self.at.get().ok_or_else(|| crate::w("w_location_failed"))
    }
    fn location_allowed(&self) -> bool {
        true
    }
    fn make_channel(&self, ch: &ChannelSpec) {
        self.channels.borrow_mut().push(ch.clone());
    }
    fn notify(&self, note: &Note) {
        self.notes.borrow_mut().push(note.clone());
    }
    fn widgets_changed(&self) {
        self.widgets.set(self.widgets.get() + 1);
    }
    fn run_job(&self, job: &str, _network: bool) {
        self.jobs.borrow_mut().push(job.into());
    }
    fn every(&self, job: &str, minutes: i64) {
        self.jobs
            .borrow_mut()
            .push(format!("{job} every {minutes}"));
    }
    fn secret(&self, name: &str) -> Option<String> {
        self.secrets.borrow().get(name).cloned()
    }
    fn keep_secret(&self, name: &str, value: Option<&str>) -> Result<(), String> {
        let mut s = self.secrets.borrow_mut();
        match value {
            Some(v) => s.insert(name.into(), v.into()),
            None => s.remove(name),
        };
        Ok(())
    }
}
