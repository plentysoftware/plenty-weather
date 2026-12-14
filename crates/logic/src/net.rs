//! Weather's own network, through Plenty Core's plain-Rust pieces: `fetch_limited` for https (Weather's limits: 6 s
//! to connect with IPv6 and IPv4 raced, 15 s for everything, 4 MB) and `socket` for BOM's FTP, driven by the engine's
//! FTP state machine ([`weather::ftp`]): passive mode, BOM's own file names only, hard time and size limits.

use std::time::Duration;

use plenty_sync::http::{FetchError, FetchLimits};
use plenty_sync::socket::{Limits, Socket};
use weather::check::NetError;
use weather::ftp::{self, Action, Login, Reply, ReplyReader, Transfer};

use crate::phone::FtpConn;

/// The words for a failed fetch (0.20.4's `Net.why`).
pub fn why(e: &FetchError) -> String {
    match e {
        FetchError::NotHttps => NetError::NotHttps,
        FetchError::Unreachable => NetError::Connect,
        FetchError::TooLong => NetError::Timeout,
        FetchError::Status(c) => NetError::Http(*c),
        FetchError::TooBig => NetError::TooBig,
        FetchError::CutShort => NetError::Other(e.to_string()),
    }
    .words()
}

/// Fetches an https address with Weather's limits and User-Agent: its text.
pub fn fetch(url: &str) -> Result<String, String> {
    weather::check::allowed_url(url).map_err(|e| e.words())?;
    let ua = weather::check::user_agent(crate::VERSION);
    plenty_sync::http::fetch_limited(url, FetchLimits::WEATHER, &[("User-Agent", &ua)])
        .map(|b| String::from_utf8_lossy(&b).into_owned())
        .map_err(|e| why(&e))
}

/// When Nominatim was last asked, and its answers this run (address, text), so it's asked at most once a second and
/// never twice about the same point.
struct Nominatim {
    last: Option<std::time::Instant>,
    answers: Vec<(String, String)>,
}

static NOMINATIM: std::sync::Mutex<Nominatim> = std::sync::Mutex::new(Nominatim {
    last: None,
    answers: Vec::new(),
});

/// Asks OpenStreetMap's Nominatim (its own User-Agent, at most one request a second, one at a time; the last 32
/// answers kept): its text, or why not.
pub fn fetch_nominatim(url: &str) -> Result<String, String> {
    use weather::nominatim;
    if !url.starts_with(nominatim::SERVER) {
        return Err(NetError::NotHttps.words());
    }
    let mut kept = NOMINATIM
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    if let Some((_, t)) = kept.answers.iter().find(|(u, _)| u == url) {
        return Ok(t.clone());
    }
    let gap = Duration::from_millis(nominatim::GAP_MS);
    if let Some(wait) = kept.last.and_then(|last| gap.checked_sub(last.elapsed())) {
        std::thread::sleep(wait);
    }
    let ua = nominatim::user_agent(crate::VERSION);
    let got = plenty_sync::http::fetch_limited(url, FetchLimits::WEATHER, &[("User-Agent", &ua)])
        .map(|b| String::from_utf8_lossy(&b).into_owned())
        .map_err(|e| why(&e));
    kept.last = Some(std::time::Instant::now());
    if let Ok(t) = &got {
        if kept.answers.len() >= 32 {
            kept.answers.remove(0);
        }
        kept.answers.push((url.to_string(), t.clone()));
    }
    got
}

/// Fetches every address side by side, each on its own thread; `answered` hears the count as each one ends.
pub fn fetch_all(
    urls: &[String],
    answered: &(dyn Fn(usize) + Sync),
) -> Vec<Result<String, String>> {
    let done = std::sync::atomic::AtomicUsize::new(0);
    std::thread::scope(|s| {
        let handles: Vec<_> = urls
            .iter()
            .map(|u| {
                let done = &done;
                s.spawn(move || {
                    let r = fetch(u);
                    let n = done.fetch_add(1, std::sync::atomic::Ordering::SeqCst) + 1;
                    answered(n);
                    r
                })
            })
            .collect();
        handles
            .into_iter()
            .map(|h| {
                h.join()
                    .unwrap_or_else(|_| Err(NetError::Other(String::new()).words()))
            })
            .collect()
    })
}

/// Where a short map link points (0.20.4's `MapLinks.lookUp`): the link opened one address at a time (at most 6),
/// each address read for a spot first, then the page; never to something on the person's own network.
pub fn look_up(link: &str) -> Option<(f64, f64)> {
    use plenty_sync::http::Step;
    use weather::maplinks;
    let limits = FetchLimits {
        connect: Duration::from_secs(6),
        total: Duration::from_secs(12),
        max_bytes: maplinks::MAX_PAGE_BYTES as u64,
    };
    let mut url = maplinks::lookup_start(link);
    for _ in 0..maplinks::MAX_REDIRECTS {
        if let Some(s) = maplinks::parse(&url) {
            return Some(s);
        }
        if is_local(&url) {
            return None;
        }
        let step = plenty_sync::http::fetch_step(
            &url,
            limits,
            &[
                ("User-Agent", maplinks::LOOKUP_USER_AGENT),
                ("Accept", "text/html"),
            ],
        )
        .ok()?;
        match step {
            Step::Redirect(next) => url = next,
            Step::Page(b) => {
                let page = String::from_utf8_lossy(&b);
                return maplinks::from_page(&page).or_else(|| maplinks::parse(&url));
            }
        }
    }
    maplinks::parse(&url)
}

/// Whether an address's host is on the person's own network (an address, never a name, is checked: names are
/// looked up by the network piece, which only goes to https).
pub fn is_local(url: &str) -> bool {
    let rest = url.split("://").nth(1).unwrap_or(url);
    let host = rest.split(['/', '?', '#']).next().unwrap_or("");
    let host = host.rsplit_once('@').map_or(host, |(_, h)| h);
    let bare = host
        .trim_start_matches('[')
        .split(']')
        .next()
        .unwrap_or(host);
    let bare = if bare.matches(':').count() == 1 {
        bare.split(':').next().unwrap_or(bare)
    } else {
        bare
    };
    if bare.eq_ignore_ascii_case("localhost") || bare.ends_with(".local") {
        return true;
    }
    match bare.parse::<std::net::IpAddr>() {
        Ok(std::net::IpAddr::V4(a)) => a.is_private() || a.is_loopback() || a.is_link_local(),
        Ok(std::net::IpAddr::V6(a)) => {
            a.is_loopback() || a.segments().first().is_some_and(|s| (s & 0xfe00) == 0xfc00)
        }
        Err(_) => false,
    }
}

/// A conversation with BOM's FTP server.
pub struct BomFtp {
    ctl: Socket,
    host: String,
    reader: ReplyReader,
    limits: Limits,
}

fn ftp_words(e: &ftp::FtpError) -> String {
    e.words()
}

impl BomFtp {
    /// Connects, logs in anonymously, binary mode.
    pub fn open() -> Result<BomFtp, String> {
        let limits = Limits {
            connect: Duration::from_millis(ftp::CONNECT_MS),
            read: Duration::from_millis(ftp::READ_MS),
            total: Duration::from_millis(ftp::TOTAL_MS),
        };
        let ctl = Socket::connect(ftp::HOST, ftp::PORT, limits).map_err(|e| e.to_string())?;
        let host = ctl
            .peer()
            .map(|p| p.ip().to_string())
            .unwrap_or_else(|| ftp::HOST.to_string());
        let mut f = BomFtp {
            ctl,
            host,
            reader: ReplyReader::new(),
            limits,
        };
        let mut login = Login::new();
        loop {
            let r = f.reply()?;
            match login.on_reply(r).map_err(|e| ftp_words(&e))? {
                Action::Send(c) => f.send(&c)?,
                Action::Ready => return Ok(f),
                _ => return Err(ftp_words(&ftp::FtpError::Unexpected)),
            }
        }
    }

    fn reply(&mut self) -> Result<Reply, String> {
        let mut lines = 0;
        loop {
            let line = self.ctl.read_line(8192).map_err(|e| e.to_string())?;
            let Some(line) = line else {
                return Err(ftp_words(&self.reader.closed()));
            };
            if let Some(r) = self.reader.line(&line).map_err(|e| ftp_words(&e))? {
                return Ok(r);
            }
            lines += 1;
            if lines > ftp::MAX_REPLY_LINES {
                return Err(ftp_words(&ftp::FtpError::Odd));
            }
        }
    }

    fn send(&mut self, cmd: &str) -> Result<(), String> {
        self.ctl
            .write_all(format!("{cmd}\r\n").as_bytes())
            .map_err(|e| e.to_string())
    }

    fn transfer(&mut self, mut t: Transfer) -> Result<Vec<u8>, String> {
        let mut action = t.start();
        let mut data: Option<Socket> = None;
        loop {
            action = match action {
                Action::Send(c) => {
                    self.send(&c)?;
                    let r = self.reply()?;
                    t.on_reply(r).map_err(|e| ftp_words(&e))?
                }
                Action::OpenData(port) => {
                    let s =
                        Socket::connect_until(&self.host, port, self.limits, self.ctl.deadline())
                            .map_err(|e| e.to_string())?;
                    data = Some(s);
                    t.data_opened().map_err(|e| ftp_words(&e))?
                }
                Action::ReadData { max } => {
                    let Some(mut s) = data.take() else {
                        return Err(ftp_words(&ftp::FtpError::NoData));
                    };
                    let bytes = s.read_to_end(max).map_err(|e| e.to_string())?;
                    s.close();
                    t.data(&bytes).map_err(|e| ftp_words(&e))?;
                    t.data_done().map_err(|e| ftp_words(&e))?
                }
                Action::AwaitReply => {
                    let r = self.reply()?;
                    t.on_reply(r).map_err(|e| ftp_words(&e))?
                }
                Action::Finished(b) => return Ok(b),
                Action::Ready => return Err(ftp_words(&ftp::FtpError::Unexpected)),
            };
        }
    }
}

impl FtpConn for BomFtp {
    fn cwd(&mut self, dir: &str) -> Result<(), String> {
        let c = ftp::cwd(dir).map_err(|e| ftp_words(&e))?;
        self.send(&c)?;
        self.reply()?.expect(250).map_err(|e| ftp_words(&e))?;
        Ok(())
    }

    fn list(&mut self, pattern: &str) -> Result<Vec<String>, String> {
        let t = Transfer::list(pattern).map_err(|e| ftp_words(&e))?;
        Ok(ftp::parse_listing(&self.transfer(t)?))
    }

    fn get(&mut self, name: &str) -> Result<Vec<u8>, String> {
        let t = Transfer::get(name).map_err(|e| ftp_words(&e))?;
        self.transfer(t)
    }
}

impl Drop for BomFtp {
    fn drop(&mut self) {
        let _ = self.send(ftp::QUIT);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn short_links_never_go_home() {
        assert!(is_local("https://192.168.1.4/x"));
        assert!(is_local("https://localhost:8080/"));
        assert!(is_local("https://[::1]/"));
        assert!(!is_local("https://maps.app.goo.gl/abc"));
        assert!(look_up("https://192.168.1.4/maps").is_none());
        assert_eq!(
            look_up("https://maps.google.com/?q=-19.26,146.82"),
            Some((-19.26, 146.82))
        );
    }

    #[test]
    fn fetch_is_https_only() {
        assert!(fetch("http://api.open-meteo.com/v1/forecast").is_err());
        assert_eq!(
            why(&FetchError::Status(404)),
            NetError::Http(404).words(),
            "BOM's own words for a missing place"
        );
    }
}
