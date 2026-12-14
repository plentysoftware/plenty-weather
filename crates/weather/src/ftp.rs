//! BOM's anonymous FTP for the radar pictures (ftp.bom.gov.au, the only way BOM offers them), as our own small,
//! read-only client without the sockets (Declan's choice, 14 December 2026): passive mode, BOM's anonymous login,
//! binary mode, only BOM's own file names asked for or accepted, a hard time limit on everything and size limits on
//! what comes back. The phone side (Plenty Core) opens the control and data connections and feeds this the lines
//! and bytes; this says what to send next and reads the answers. Nothing about the person is sent.

use crate::words::{fill, w};

/// BOM's FTP server.
pub const HOST: &str = "ftp.bom.gov.au";
/// Its control port.
pub const PORT: u16 = 21;
/// The radar pictures' folder.
pub const RADAR_DIR: &str = "/anon/gen/radar";
/// The layers' folder.
pub const LAYERS_DIR: &str = "/anon/gen/radar_transparencies";
/// The connect limit (ms).
pub const CONNECT_MS: u64 = 8_000;
/// The limit on each read (ms).
pub const READ_MS: u64 = 15_000;
/// The limit on a whole radar load (ms): the hard time limit on everything.
pub const TOTAL_MS: u64 = 60_000;
/// The biggest picture or layer taken.
pub const MAX_FILE: usize = 3 * 1024 * 1024;
/// The biggest folder listing taken.
pub const MAX_LIST: usize = 2 * 1024 * 1024;
/// The most lines one reply may have.
pub const MAX_REPLY_LINES: usize = 200;
/// The anonymous login's password (BOM's anonymous login wants an address-like word).
pub const PASSWORD: &str = "plenty-weather@";

/// Why talking to BOM's radar server failed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FtpError {
    /// The server answered with a code that isn't the one wanted.
    Said(u16, String),
    /// The server closed the connection.
    Closed,
    /// A line that isn't an FTP reply.
    Unexpected,
    /// It wouldn't open a data connection.
    NoData,
    /// A passive-mode answer without an address.
    Odd,
    /// More than the size limit.
    TooBig,
    /// More than the time limit.
    TooLong,
    /// A name or folder that isn't BOM's.
    BadName,
}

impl FtpError {
    /// In plain words.
    pub fn words(&self) -> String {
        match self {
            FtpError::Said(_, t) => fill("w_ftp_said", &[t]),
            FtpError::Closed => w("w_ftp_closed"),
            FtpError::Unexpected => w("w_ftp_unexpected"),
            FtpError::NoData => w("w_ftp_no_data"),
            FtpError::Odd => w("w_ftp_odd"),
            FtpError::TooBig => w("w_ftp_too_big"),
            FtpError::TooLong => w("w_ftp_too_long"),
            FtpError::BadName => w("w_ftp_bad_name"),
        }
    }
}

/// A name this ever asks for or accepts: BOM's radar and layer files only (`[A-Za-z0-9._*-]{3,80}`).
pub fn safe_name(name: &str) -> bool {
    (3..=80).contains(&name.len())
        && name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'*' | b'-'))
}

/// A folder this ever changes to (`/[a-z_/]+`).
pub fn safe_dir(dir: &str) -> bool {
    dir.len() > 1
        && dir.starts_with('/')
        && dir
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b == b'_' || b == b'/')
}

/// One reply: its code and text (lines of a long reply joined with new lines).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reply {
    /// "220"
    pub code: u16,
    /// What it said.
    pub text: String,
}

impl Reply {
    /// The reply, when its class (first digit) is the wanted one; else why not.
    pub fn expect(self, code: u16) -> Result<Reply, FtpError> {
        if self.code / 100 == code / 100 {
            Ok(self)
        } else {
            Err(FtpError::Said(self.code, self.text))
        }
    }
}

/// Reads replies line by line: "220-…" lines until "220 …".
#[derive(Debug, Default)]
pub struct ReplyReader {
    open: Option<(u16, String, usize)>,
}

impl ReplyReader {
    /// A new reader.
    pub fn new() -> Self {
        ReplyReader::default()
    }

    /// One line (a trailing "\r" is dropped). `Ok(Some(reply))` when a reply is whole.
    pub fn line(&mut self, line: &str) -> Result<Option<Reply>, FtpError> {
        let line = line.strip_suffix('\r').unwrap_or(line);
        if let Some((code, mut text, n)) = self.open.take() {
            if line.starts_with(&format!("{code} ")) {
                return Ok(Some(Reply { code, text }));
            }
            if n + 1 >= MAX_REPLY_LINES {
                // 0.20.4 stopped reading after 200 lines and took what it had
                return Ok(Some(Reply { code, text }));
            }
            text.push('\n');
            text.push_str(line);
            self.open = Some((code, text, n + 1));
            return Ok(None);
        }
        let code = line
            .get(..3)
            .filter(|c| c.bytes().all(|b| b.is_ascii_digit()))
            .and_then(|c| c.parse::<u16>().ok())
            .ok_or(FtpError::Unexpected)?;
        let text = line.get(4..).unwrap_or_default().to_string();
        if line.as_bytes().get(3) == Some(&b'-') {
            self.open = Some((code, text, 0));
            Ok(None)
        } else {
            Ok(Some(Reply { code, text }))
        }
    }

    /// The connection closed: an unfinished reply is a problem.
    pub fn closed(&mut self) -> FtpError {
        FtpError::Closed
    }
}

/// Reads every reply in some text (a saved conversation), in order.
pub fn replies(text: &str) -> Result<Vec<Reply>, FtpError> {
    let mut r = ReplyReader::new();
    let mut out = Vec::new();
    for line in text.split('\n') {
        if line.is_empty() {
            continue;
        }
        if let Some(reply) = r.line(line)? {
            out.push(reply);
        }
    }
    Ok(out)
}

/// The data port from a passive-mode reply ("227 Entering Passive Mode (134,178,253,145,180,209)"). The address in
/// it is never used: the data connection always goes to the server already talked to.
pub fn pasv_port(reply: &Reply) -> Result<u16, FtpError> {
    if reply.code != 227 {
        return Err(FtpError::NoData);
    }
    let t = &reply.text;
    // the first run of six numbers separated by commas
    let bytes = t.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes.get(i).is_some_and(u8::is_ascii_digit) {
            let rest = t.get(i..).unwrap_or_default();
            let mut nums: Vec<u32> = Vec::new();
            let mut cur = String::new();
            for c in rest.chars() {
                if c.is_ascii_digit() {
                    cur.push(c);
                } else if c == ',' && !cur.is_empty() && nums.len() < 5 {
                    nums.push(cur.parse().unwrap_or(u32::MAX));
                    cur.clear();
                } else {
                    break;
                }
            }
            if !cur.is_empty() {
                nums.push(cur.parse().unwrap_or(u32::MAX));
            }
            if nums.len() == 6 {
                let (p1, p2) = (
                    nums.get(4).copied().unwrap_or(0),
                    nums.get(5).copied().unwrap_or(0),
                );
                return u16::try_from(p1 * 256 + p2).map_err(|_| FtpError::Odd);
            }
            i += rest
                .find(|c: char| !c.is_ascii_digit())
                .unwrap_or(rest.len())
                .max(1);
        } else {
            i += 1;
        }
    }
    Err(FtpError::Odd)
}

/// What to do next.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    /// Send this command (the line, without "\r\n").
    Send(String),
    /// Open the data connection to this port on the same server, then call `data_opened`.
    OpenData(u16),
    /// Read the data connection to its end (at most `max` bytes), then call `data_done`.
    ReadData {
        /// The most bytes allowed.
        max: usize,
    },
    /// Wait for the next reply.
    AwaitReply,
    /// Logged in and in binary mode.
    Ready,
    /// The transfer is done: here's what came (empty for "nothing matches").
    Finished(Vec<u8>),
}

/// The login: welcome (220), `USER anonymous` (331 asks for the password; 230 is in), `PASS`, `TYPE I` (200).
#[derive(Debug, Default)]
pub struct Login {
    step: u8,
}

impl Login {
    /// A new login, waiting for the welcome.
    pub fn new() -> Self {
        Login::default()
    }

    /// The next reply.
    pub fn on_reply(&mut self, reply: Reply) -> Result<Action, FtpError> {
        match self.step {
            0 => {
                reply.expect(220)?;
                self.step = 1;
                Ok(Action::Send("USER anonymous".into()))
            }
            1 => {
                if reply.code == 331 {
                    self.step = 2;
                    Ok(Action::Send(format!("PASS {PASSWORD}")))
                } else {
                    reply.expect(230)?;
                    self.step = 3;
                    Ok(Action::Send("TYPE I".into()))
                }
            }
            2 => {
                reply.expect(230)?;
                self.step = 3;
                Ok(Action::Send("TYPE I".into()))
            }
            3 => {
                reply.expect(200)?;
                self.step = 4;
                Ok(Action::Ready)
            }
            _ => Err(FtpError::Unexpected),
        }
    }
}

/// Changing folder: the command, only for BOM's folders. Its reply must be 250.
pub fn cwd(dir: &str) -> Result<String, FtpError> {
    if safe_dir(dir) {
        Ok(format!("CWD {dir}"))
    } else {
        Err(FtpError::BadName)
    }
}

/// The goodbye.
pub const QUIT: &str = "QUIT";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TStep {
    Pasv,
    Opened,
    Start,
    Reading,
    Done,
    Over,
}

/// One transfer: a listing (`NLST pattern`) or a file (`RETR name`) over a passive data connection.
#[derive(Debug)]
pub struct Transfer {
    cmd: String,
    list: bool,
    max: usize,
    step: TStep,
    data: Vec<u8>,
}

impl Transfer {
    /// A listing of the files matching `pattern` (BOM's server understands * in a pattern).
    pub fn list(pattern: &str) -> Result<Transfer, FtpError> {
        if !safe_name(pattern) {
            return Err(FtpError::BadName);
        }
        Ok(Transfer {
            cmd: format!("NLST {pattern}"),
            list: true,
            max: MAX_LIST,
            step: TStep::Pasv,
            data: Vec::new(),
        })
    }

    /// One file.
    pub fn get(name: &str) -> Result<Transfer, FtpError> {
        if !safe_name(name) || name.contains('*') {
            return Err(FtpError::BadName);
        }
        Ok(Transfer {
            cmd: format!("RETR {name}"),
            list: false,
            max: MAX_FILE,
            step: TStep::Pasv,
            data: Vec::new(),
        })
    }

    /// The first command.
    pub fn start(&self) -> Action {
        Action::Send("PASV".into())
    }

    /// The next reply on the control connection.
    pub fn on_reply(&mut self, reply: Reply) -> Result<Action, FtpError> {
        match self.step {
            TStep::Pasv => {
                let port = pasv_port(&reply)?;
                self.step = TStep::Opened;
                Ok(Action::OpenData(port))
            }
            TStep::Start => {
                if reply.code / 100 == 1 {
                    self.step = TStep::Reading;
                    Ok(Action::ReadData { max: self.max })
                } else if self.list && (reply.code == 450 || reply.code == 550) {
                    // nothing matches (that radar has no pictures just now)
                    self.step = TStep::Over;
                    Ok(Action::Finished(Vec::new()))
                } else {
                    Err(FtpError::Said(reply.code, reply.text))
                }
            }
            TStep::Done => {
                reply.expect(226)?;
                self.step = TStep::Over;
                Ok(Action::Finished(std::mem::take(&mut self.data)))
            }
            _ => Err(FtpError::Unexpected),
        }
    }

    /// The data connection is open: send the command.
    pub fn data_opened(&mut self) -> Result<Action, FtpError> {
        if self.step != TStep::Opened {
            return Err(FtpError::Unexpected);
        }
        self.step = TStep::Start;
        Ok(Action::Send(self.cmd.clone()))
    }

    /// Some data came (call as it arrives): more than the limit stops it.
    pub fn data(&mut self, bytes: &[u8]) -> Result<(), FtpError> {
        if self.step != TStep::Reading {
            return Err(FtpError::Unexpected);
        }
        if self.data.len() + bytes.len() > self.max {
            return Err(FtpError::TooBig);
        }
        self.data.extend_from_slice(bytes);
        Ok(())
    }

    /// The data connection ended: wait for the 226.
    pub fn data_done(&mut self) -> Result<Action, FtpError> {
        if self.step != TStep::Reading {
            return Err(FtpError::Unexpected);
        }
        self.step = TStep::Done;
        Ok(Action::AwaitReply)
    }
}

/// A listing's file names: each line's last part after "/", only BOM's names.
pub fn parse_listing(bytes: &[u8]) -> Vec<String> {
    // ISO-8859-1: each byte is its own character
    let text: String = bytes.iter().map(|b| char::from(*b)).collect();
    text.lines()
        .map(|l| {
            let t = l.trim();
            t.rsplit('/').next().unwrap_or(t).to_string()
        })
        .filter(|n| safe_name(n))
        .collect()
}

/// A hard limit on a whole job's time.
#[derive(Debug, Clone, Copy)]
pub struct Deadline {
    end: u64,
}

impl Deadline {
    /// A limit `ms` from `now` (ms on any steady clock).
    pub fn new(now: u64, ms: u64) -> Deadline {
        Deadline {
            end: now.saturating_add(ms),
        }
    }

    /// Fine, or too long.
    pub fn check(&self, now: u64) -> Result<(), FtpError> {
        if now > self.end {
            Err(FtpError::TooLong)
        } else {
            Ok(())
        }
    }

    /// How long is left (ms), for each read's own limit (never more than [`READ_MS`]).
    pub fn left(&self, now: u64) -> u64 {
        self.end.saturating_sub(now).min(READ_MS)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn r(code: u16, text: &str) -> Reply {
        Reply {
            code,
            text: text.into(),
        }
    }

    #[test]
    fn names() {
        assert!(safe_name("IDR1063.T.202612051349.png"));
        assert!(safe_name("IDR1063.T.*"));
        assert!(!safe_name("../etc"));
        assert!(!safe_name("a b"));
        assert!(!safe_name("ab"));
        assert!(!safe_name(&"a".repeat(81)));
        assert!(safe_dir(RADAR_DIR) && safe_dir(LAYERS_DIR));
        assert!(!safe_dir("/anon/../x") && !safe_dir("anon") && !safe_dir("/"));
        assert_eq!(cwd(RADAR_DIR), Ok("CWD /anon/gen/radar".into()));
        assert_eq!(cwd("/a b"), Err(FtpError::BadName));
    }

    #[test]
    fn replies_over_several_lines() {
        let all = replies(
            "220-Welcome\r\n220-\r\n220-more\r\n220 \r\n331 Please specify the password.\r\n",
        )
        .unwrap();
        assert_eq!(all.len(), 2);
        assert_eq!(all[0].code, 220);
        // as 0.20.4: the later lines are kept whole
        assert_eq!(all[0].text, "Welcome\n220-\n220-more");
        assert_eq!(all[1], r(331, "Please specify the password."));
        assert_eq!(replies("hello"), Err(FtpError::Unexpected));
        let mut rr = ReplyReader::new();
        assert_eq!(rr.line("220-x"), Ok(None));
        for _ in 0..MAX_REPLY_LINES - 1 {
            assert_eq!(rr.line("more"), Ok(None));
        }
        assert!(rr.line("more").unwrap().is_some());
        assert_eq!(rr.closed(), FtpError::Closed);
        assert_eq!(
            r(550, "x").expect(250),
            Err(FtpError::Said(550, "x".into()))
        );
        assert_eq!(
            FtpError::Said(550, "No such file".into()).words(),
            "BOM's radar server said: No such file"
        );
        assert_eq!(
            FtpError::TooBig.words(),
            "BOM's radar server sent far too much"
        );
    }

    #[test]
    fn passive_mode() {
        assert_eq!(
            pasv_port(&r(227, "Entering Passive Mode (134,178,253,145,180,209).")),
            Ok(180 * 256 + 209)
        );
        assert_eq!(
            pasv_port(&r(227, "=134,178,253,145,46,4")),
            Ok(46 * 256 + 4)
        );
        assert_eq!(
            pasv_port(&r(227, "Entering Passive Mode")),
            Err(FtpError::Odd)
        );
        assert_eq!(pasv_port(&r(227, "(1,2,3,4,999,999)")), Err(FtpError::Odd));
        assert_eq!(pasv_port(&r(500, "no")), Err(FtpError::NoData));
    }

    #[test]
    fn logging_in() {
        let mut l = Login::new();
        assert_eq!(
            l.on_reply(r(220, "")),
            Ok(Action::Send("USER anonymous".into()))
        );
        assert_eq!(
            l.on_reply(r(331, "")),
            Ok(Action::Send("PASS plenty-weather@".into()))
        );
        assert_eq!(l.on_reply(r(230, "")), Ok(Action::Send("TYPE I".into())));
        assert_eq!(l.on_reply(r(200, "")), Ok(Action::Ready));
        assert!(l.on_reply(r(200, "")).is_err());
        let mut quick = Login::new();
        quick.on_reply(r(220, "")).unwrap();
        assert_eq!(
            quick.on_reply(r(230, "")),
            Ok(Action::Send("TYPE I".into()))
        );
        let mut busy = Login::new();
        assert_eq!(
            busy.on_reply(r(421, "Too many users")),
            Err(FtpError::Said(421, "Too many users".into()))
        );
    }

    #[test]
    fn transfers() {
        let mut t = Transfer::get("IDR1063.T.202612140814.png").unwrap();
        assert_eq!(t.start(), Action::Send("PASV".into()));
        assert_eq!(
            t.on_reply(r(227, "(1,2,3,4,1,1)")),
            Ok(Action::OpenData(257))
        );
        assert_eq!(
            t.data_opened(),
            Ok(Action::Send("RETR IDR1063.T.202612140814.png".into()))
        );
        assert_eq!(
            t.on_reply(r(150, "Opening")),
            Ok(Action::ReadData { max: MAX_FILE })
        );
        t.data(b"\x89PNG").unwrap();
        assert_eq!(t.data_done(), Ok(Action::AwaitReply));
        assert_eq!(
            t.on_reply(r(226, "Transfer complete.")),
            Ok(Action::Finished(b"\x89PNG".to_vec()))
        );
        // too big
        let mut big = Transfer::get("IDR1063.background.png").unwrap();
        big.on_reply(r(227, "(1,2,3,4,1,1)")).unwrap();
        big.data_opened().unwrap();
        big.on_reply(r(150, "")).unwrap();
        assert_eq!(big.data(&vec![0; MAX_FILE + 1]), Err(FtpError::TooBig));
        // a missing file is a problem; a listing with nothing in it is empty
        let mut missing = Transfer::get("IDR1063.nothere.png").unwrap();
        missing.on_reply(r(227, "(1,2,3,4,1,1)")).unwrap();
        missing.data_opened().unwrap();
        assert_eq!(
            missing.on_reply(r(550, "Failed to open file.")),
            Err(FtpError::Said(550, "Failed to open file.".into()))
        );
        for code in [450, 550] {
            let mut l = Transfer::list("IDR999.T.*").unwrap();
            l.on_reply(r(227, "(1,2,3,4,1,1)")).unwrap();
            l.data_opened().unwrap();
            assert_eq!(
                l.on_reply(r(code, "No files")),
                Ok(Action::Finished(vec![]))
            );
        }
        assert!(Transfer::get("IDR*.png").is_err());
        assert!(Transfer::list("../x").is_err());
        let mut out_of_order = Transfer::list("IDR1063.T.*").unwrap();
        assert!(out_of_order.data_opened().is_err());
        assert!(out_of_order.data(b"x").is_err());
        assert!(out_of_order.data_done().is_err());
    }

    #[test]
    fn listings_and_time() {
        let names = parse_listing(b"IDR1063.T.202612140814.png\r\n/anon/gen/radar/IDR1063.T.202612140819.png\r\nbad name\r\n\xff\r\n");
        assert_eq!(
            names,
            vec!["IDR1063.T.202612140814.png", "IDR1063.T.202612140819.png"]
        );
        let d = Deadline::new(1000, 60_000);
        assert!(d.check(61_000).is_ok());
        assert_eq!(d.check(61_001), Err(FtpError::TooLong));
        assert_eq!(d.left(1000), READ_MS);
        assert_eq!(d.left(60_000), 1000);
        assert_eq!(d.left(99_999), 0);
    }
}
