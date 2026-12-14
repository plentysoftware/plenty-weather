//! A place out of a map link or pasted text (0.20.4's `MapLinks.kt` forms, read by our own code). Most links carry
//! the spot in the link itself and are read here without asking anyone:
//!
//! - coordinates: "-19.26, 146.82", "19.26 S 146.82 E", "-19.26 146.82", "19.26°S 146.82°E"
//! - `geo:` links (Android's own, Plenty Maps, CoMaps, Organic Maps, OsmAnd, any app's Share › location)
//! - Google Maps (the pin's `!3d…!4d…`, `@lat,lon`, `?q=`, `?query=`, `?ll=`, `/dir/`, `/search/`, `/place/`),
//!   Apple Maps (`?ll=`, `?q=`, `?coordinate=`, `?sll=`, `?daddr=`), OpenStreetMap (`#map=`, `mlat`/`mlon`, `osm.org/go`
//!   short links), Waze (`ll=`, `to=ll.`, `/ul/h` short links), HERE WeGo, Bing Maps (`cp=`), OsmAnd, Organic Maps
//!   and CoMaps (ge0 links, omaps.app, comaps.at)
//!
//! Short links (maps.app.goo.gl, goo.gl/maps, maps.apple/p, apple.co) hide the spot: [`needs_lookup`] says whose
//! they are, and only after the person says yes does the app open the link once (through Plenty Core's network
//! piece, https only, never to the person's own network) and read the spot out of where it ends ([`parse`]) or out
//! of the page ([`from_page`]).

use crate::geo;

/// A spot: latitude, longitude.
pub type Spot = (f64, f64);

/// The most redirects a short link may take.
pub const MAX_REDIRECTS: usize = 6;
/// How much of a short link's page is read.
pub const MAX_PAGE_BYTES: usize = 256 * 1024;
/// The User-Agent a short-link look-up sends (some links only redirect for a browser), as 0.20.4.
pub const LOOKUP_USER_AGENT: &str = "Mozilla/5.0 (Linux; Android 14) PlentyWeather";

fn digits(s: &[u8], at: usize, min: usize, max: usize) -> Option<usize> {
    let mut n = 0;
    while n < max && s.get(at + n).is_some_and(u8::is_ascii_digit) {
        n += 1;
    }
    if n >= min {
        Some(at + n)
    } else {
        None
    }
}

/// `-?\d{1,int}(\.\d+)?` at `at`: the number and where it ends.
fn number(s: &[u8], at: usize, int: usize, sign: bool) -> Option<(f64, usize)> {
    let mut i = at;
    if sign && s.get(i) == Some(&b'-') {
        i += 1;
    }
    let mut end = digits(s, i, 1, int)?;
    if s.get(end) == Some(&b'.') {
        if let Some(e) = digits(s, end + 1, 1, usize::MAX) {
            end = e;
        }
    }
    let text = std::str::from_utf8(s.get(at..end)?).ok()?;
    text.parse::<f64>().ok().map(|v| (v, end))
}

fn lat_at(s: &[u8], at: usize) -> Option<(f64, usize)> {
    number(s, at, 2, true)
}

fn lon_at(s: &[u8], at: usize) -> Option<(f64, usize)> {
    number(s, at, 3, true)
}

fn is_space(b: u8) -> bool {
    matches!(b, b' ' | b'\t' | b'\n' | b'\r' | 0x0b | 0x0c)
}

fn skip_space(s: &[u8], mut at: usize) -> usize {
    while s.get(at).is_some_and(|b| is_space(*b)) {
        at += 1;
    }
    at
}

/// `\s*(?:,|%2C|%2c|\s)\s*`
fn sep(s: &[u8], at: usize) -> Option<usize> {
    let a = skip_space(s, at);
    let rest = s.get(a..).unwrap_or_default();
    if rest.starts_with(b",") {
        Some(skip_space(s, a + 1))
    } else if rest.starts_with(b"%2C") || rest.starts_with(b"%2c") {
        Some(skip_space(s, a + 3))
    } else if a > at {
        Some(a)
    } else {
        None
    }
}

fn lit(s: &[u8], at: usize, l: &str) -> Option<usize> {
    if s.get(at..)?.starts_with(l.as_bytes()) {
        Some(at + l.len())
    } else {
        None
    }
}

/// Every place `needle` starts in `s`.
fn finds<'a>(s: &'a [u8], needle: &'a str) -> impl Iterator<Item = usize> + 'a {
    let n = needle.as_bytes();
    (0..s.len()).filter(move |&i| s.get(i..).is_some_and(|r| r.starts_with(n)))
}

fn pair(s: &[u8], at: usize, between: impl Fn(&[u8], usize) -> Option<usize>) -> Option<Spot> {
    let (lat, e) = lat_at(s, at)?;
    let b = between(s, e)?;
    let (lon, _) = lon_at(s, b)?;
    Some((lat, lon))
}

fn ok(spot: Option<Spot>) -> Option<Spot> {
    spot.filter(|(a, b)| geo::valid(*a, *b))
}

type Pattern = fn(&[u8]) -> Vec<Spot>;
type Between = dyn Fn(&[u8], usize) -> Option<usize>;

fn after_each(s: &[u8], marker: &str, f: impl Fn(&[u8], usize) -> Option<Spot>) -> Vec<Spot> {
    finds(s, marker)
        .filter_map(|i| f(s, i + marker.len()))
        .collect()
}

/// The patterns, most precise first (0.20.4's order).
const PATTERNS: [Pattern; 13] = [
    // Google's own pin: ...!3d-19.26!4d146.82
    |s| after_each(s, "!3d", |s, i| pair(s, i, |s, e| lit(s, e, "!4d"))),
    // geo:0,0?q=-19.25,146.79(Name)
    |s| after_each(s, "geo:0,0?q=", |s, i| pair(s, i, sep)),
    // geo:-19.25,146.79
    |s| after_each(s, "geo:", |s, i| pair(s, i, |s, e| lit(s, e, ","))),
    // Apple's newer links: coordinate=-19.25,146.79
    |s| {
        let mut v = after_each(s, "?coordinate=", |s, i| pair(s, i, sep));
        v.extend(after_each(s, "&coordinate=", |s, i| pair(s, i, sep)));
        v
    },
    // Waze: to=ll.-19.25%2C146.79
    |s| after_each(s, "ll.", |s, i| pair(s, i, sep)),
    // OpenStreetMap: mlat=..&mlon=..
    |s| {
        after_each(s, "mlat=", |s, i| {
            pair(s, i, |s, e| {
                let a = lit(s, e, "&")?;
                let a = lit(s, a, "amp;").unwrap_or(a);
                lit(s, a, "mlon=")
            })
        })
    },
    // q, ll, query, center, daddr, destination, sll, saddr, pin (OsmAnd), map= (HERE: map=lat,lon,zoom)
    |s| {
        let keys = [
            "q",
            "ll",
            "query",
            "center",
            "daddr",
            "destination",
            "sll",
            "saddr",
            "map",
            "pin",
        ];
        let mut out = Vec::new();
        for (i, b) in s.iter().enumerate() {
            if !matches!(b, b'?' | b'&' | b'#') {
                continue;
            }
            for k in keys {
                if let Some(a) = lit(s, i + 1, k).and_then(|a| lit(s, a, "=")) {
                    let a = lit(s, a, "loc:").unwrap_or(a);
                    if let Some(p) = pair(s, a, sep) {
                        out.push(p);
                    }
                }
            }
        }
        out
    },
    // Bing: cp=-19.25~146.79
    |s| {
        let mut v = after_each(s, "?cp=", |s, i| pair(s, i, |s, e| lit(s, e, "~")));
        v.extend(after_each(s, "&cp=", |s, i| {
            pair(s, i, |s, e| lit(s, e, "~"))
        }));
        v
    },
    // OpenStreetMap and many others: #map=15/-19.25/146.79
    |s| {
        after_each(s, "map=", |s, i| {
            let (_, z) = number(s, i, 2, false)?;
            let a = lit(s, z, "/")?;
            pair(s, a, |s, e| lit(s, e, "/"))
        })
    },
    // OsmAnd: ?lat=..&lon=..
    |s| {
        let f = |s: &[u8], i: usize| {
            pair(s, i, |s, e| {
                let a = lit(s, e, "&")?;
                let a = lit(s, a, "amp;").unwrap_or(a);
                lit(s, a, "lon=").or_else(|| lit(s, a, "lng="))
            })
        };
        let mut v = after_each(s, "?lat=", f);
        v.extend(after_each(s, "&lat=", f));
        v
    },
    // Google: /@-19.25,146.79,15z
    |s| after_each(s, "@", |s, i| pair(s, i, |s, e| lit(s, e, ","))),
    // Google: /dir//-19.25,146.79 and /search/-19.25,+146.79 and /place/-19.25,146.79
    |s| {
        let between = |s: &[u8], e: usize| {
            let a = lit(s, e, ",")?;
            let a = skip_space(s, a);
            Some(lit(s, a, "+").unwrap_or(a))
        };
        let mut out = Vec::new();
        for m in ["/dir/", "/search/", "/place/"] {
            out.extend(after_each(s, m, |s, i| {
                pair(s, i, between).or_else(|| {
                    // one path part in between: [^/]*/
                    let rest = s.get(i..)?;
                    let slash = rest.iter().position(|b| *b == b'/')?;
                    pair(s, i + slash + 1, between)
                })
            }));
        }
        out
    },
    // HERE share links: share.here.com/l/-19.25,146.79
    |s| after_each(s, "here.com/l/", |s, i| pair(s, i, |s, e| lit(s, e, ","))),
];

/// The spot in some text or a link, or `None`. Never asks the internet.
pub fn parse(text: &str) -> Option<Spot> {
    let raw = text.trim();
    if raw.is_empty() {
        return None;
    }
    let t = decode(raw);
    let s = t.as_bytes();
    for p in PATTERNS {
        if let Some(spot) = p(s).into_iter().find(|(a, b)| geo::valid(*a, *b)) {
            return Some(spot);
        }
    }
    osm_short(&t)
        .or_else(|| ge0(&t))
        .or_else(|| waze_short(&t))
        .or_else(|| plain(&t))
}

/// Plain coordinates, the whole text: "-19.26, 146.82", "-19.26 146.82", "19.26 S, 146.82 E", "19.26°S 146.82°E".
fn plain(t: &str) -> Option<Spot> {
    let s = t.as_bytes();
    // ^LAT\s*[, ]\s*LON$
    if let Some((lat, e)) = lat_at(s, 0) {
        let a = skip_space(s, e);
        let a = if s.get(a) == Some(&b',') {
            skip_space(s, a + 1)
        } else {
            a
        };
        if a > e || s.get(e) == Some(&b',') {
            if let Some((lon, end)) = lon_at(s, a) {
                if end == s.len() || (end + 1 == s.len() && s.get(end) == Some(&b'\n')) {
                    if let Some(p) = ok(Some((lat, lon))) {
                        return Some(p);
                    }
                }
            }
        }
    }
    // ^(\d{1,2}(\.\d+)?)\s*°?\s*([NSns])[,\s]+(\d{1,3}(\.\d+)?)\s*°?\s*([EWew])$
    let (lat, e) = number(s, 0, 2, false)?;
    let mut i = skip_space(s, e);
    i = lit(s, i, "°").map_or(i, |a| skip_space(s, a));
    let ns = *s.get(i)?;
    if !matches!(ns, b'N' | b'S' | b'n' | b's') {
        return None;
    }
    i += 1;
    let start = i;
    while s.get(i).is_some_and(|b| *b == b',' || is_space(*b)) {
        i += 1;
    }
    if i == start {
        return None;
    }
    let (lon, e) = number(s, i, 3, false)?;
    let mut i = skip_space(s, e);
    i = lit(s, i, "°").map_or(i, |a| skip_space(s, a));
    let ew = *s.get(i)?;
    if !matches!(ew, b'E' | b'W' | b'e' | b'w') || i + 1 != s.len() {
        return None;
    }
    let lat = if matches!(ns, b'S' | b's') { -lat } else { lat };
    let lon = if matches!(ew, b'W' | b'w') { -lon } else { lon };
    ok(Some((lat, lon)))
}

/// `URLDecoder.decode` with "+" kept (a Google `/search/-19.25,+146.79` path must stay readable), a no-break space
/// as a space; text with a broken %-escape is left as it is.
pub fn decode(s: &str) -> String {
    let b = s.as_bytes();
    let mut out: Vec<u8> = Vec::with_capacity(b.len());
    let mut i = 0;
    while let Some(&c) = b.get(i) {
        if c == b'%' {
            let hex = b
                .get(i + 1..i + 3)
                .and_then(|h| std::str::from_utf8(h).ok())
                .and_then(|h| u8::from_str_radix(h, 16).ok());
            match hex {
                Some(v) => {
                    out.push(v);
                    i += 3;
                }
                None => return s.replace('\u{a0}', " "),
            }
        } else {
            out.push(c);
            i += 1;
        }
    }
    String::from_utf8_lossy(&out).replace('\u{a0}', " ")
}

const OSM_CHARS: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789_~";

fn code_after<'a>(t: &'a str, markers: &[&str], ok: impl Fn(char) -> bool) -> Option<&'a str> {
    for m in markers {
        if let Some(p) = t.find(m) {
            let rest = t.get(p + m.len()..)?;
            let end = rest.find(|c: char| !ok(c)).unwrap_or(rest.len());
            if end > 0 {
                return rest.get(..end);
            }
        }
    }
    None
}

/// OpenStreetMap's short links (`osm.org/go/xyz`, `openstreetmap.org/go/xyz`): the spot is in the code.
pub fn osm_short(t: &str) -> Option<Spot> {
    let code = code_after(t, &["osm.org/go/", "openstreetmap.org/go/"], |c| {
        c.is_ascii_alphanumeric() || matches!(c, '_' | '~' | '@' | '-')
    })?;
    let (mut x, mut y, mut z) = (0i64, 0i64, 0u32);
    for c in code.bytes() {
        let c = if c == b'@' { b'~' } else { c };
        let Some(v) = OSM_CHARS.iter().position(|&o| o == c) else {
            continue;
        };
        let mut v = v as i64;
        for _ in 0..3 {
            x <<= 1;
            if v & 32 != 0 {
                x |= 1;
            }
            v <<= 1;
            y <<= 1;
            if v & 32 != 0 {
                y |= 1;
            }
            v <<= 1;
        }
        z += 3;
        if z > 32 {
            return None;
        }
    }
    if z == 0 {
        return None;
    }
    x <<= 32 - z;
    y <<= 32 - z;
    let lon = x as f64 * 360.0 / 4294967296.0 - 180.0;
    let lat = y as f64 * 180.0 / 4294967296.0 - 90.0;
    ok(Some((lat, lon)))
}

const GE0_CHARS: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";

/// Organic Maps and CoMaps share links: `ge0://ZCCCCCCCCC/Name`, `https://omaps.app/ZCCCCCCCCC/Name`, CoMaps' own
/// (comaps.at, comaps.app) and ge0.me. One character for the zoom, then 9 for the spot.
pub fn ge0(t: &str) -> Option<Spot> {
    let mut code = None;
    for m in [
        "ge0://",
        "omaps.app/",
        "comaps.at/",
        "comaps.app/",
        "ge0.me/",
    ] {
        for (p, _) in t.match_indices(m) {
            let rest = t.get(p + m.len()..).unwrap_or_default();
            let c: String = rest.chars().take(10).collect();
            let after = rest.chars().nth(10);
            if c.len() == 10
                && c.chars()
                    .all(|ch| ch.is_ascii_alphanumeric() || ch == '_' || ch == '-')
                && after.is_none_or(|a| matches!(a, '/' | '?' | '#'))
            {
                code = Some(c);
                break;
            }
        }
        if code.is_some() {
            break;
        }
    }
    let code = code?;
    let bits = 30;
    let (mut lat, mut lon) = (0i64, 0i64);
    let mut shift: i64 = bits - 3;
    for c in code.bytes().skip(1) {
        let a = GE0_CHARS.iter().position(|&g| g == c)? as i64;
        let la = (((a >> 5) & 1) << 2) | (((a >> 3) & 1) << 1) | ((a >> 1) & 1);
        let lo = (((a >> 4) & 1) << 2) | (((a >> 2) & 1) << 1) | (a & 1);
        lat |= la << shift;
        lon |= lo << shift;
        shift -= 3;
    }
    // half the last step: 1 << (3 × (10 − 9) − 1)
    let middle = 1i64 << 2;
    lat += middle;
    lon += middle;
    let max = (1i64 << bits) - 1;
    let d_lat = lat as f64 / max as f64 * 180.0 - 90.0;
    let d_lon = lon as f64 / (max as f64 + 1.0) * 360.0 - 180.0;
    ok(Some((d_lat, d_lon)))
}

/// Waze's short links: `waze.com/ul/h` and a geohash of the spot.
pub fn waze_short(t: &str) -> Option<Spot> {
    let gh = code_after(t, &["waze.com/ul/h"], |c| {
        "0123456789bcdefghjkmnpqrstuvwxyz".contains(c)
    })?;
    if gh.len() < 5 {
        return None;
    }
    let gh = gh.get(..gh.len().min(12))?;
    ok(Some(geo::decode_geohash(gh)))
}

/// Who a short link belongs to ("Google", "Apple", "the link's owner"), if it's one that hides the spot.
pub fn needs_lookup(text: &str) -> Option<&'static str> {
    if parse(text).is_some() {
        return None;
    }
    let t = text.trim().to_lowercase();
    let mut owner: Option<&'static str> = None;
    for scheme in ["https://", "http://"] {
        for (p, _) in t.match_indices(scheme) {
            let rest = t.get(p + scheme.len()..).unwrap_or_default();
            let line = rest.lines().next().unwrap_or_default();
            let google = [
                "maps.app.goo.gl/",
                "goo.gl/maps/",
                "g.co/kgs/",
                "share.google/",
            ]
            .iter()
            .any(|h| rest.starts_with(h))
                || rest.strip_prefix("maps.google.").is_some_and(|r| {
                    let end = r
                        .find(|c: char| !(c.is_ascii_lowercase() || c == '.'))
                        .unwrap_or(r.len());
                    end > 0 && r.get(end..).is_some_and(|x| x.starts_with("/?cid/"))
                });
            let apple = ["maps.apple/p/", "maps.apple.com/p/", "apple.co/"]
                .iter()
                .any(|h| rest.starts_with(h))
                || line.strip_prefix("maps.apple.com/?").is_some_and(|r| {
                    ["address", "auid", "place-id"]
                        .iter()
                        .any(|k| r.contains(k))
                });
            let other = ["bit.ly/", "tinyurl.com/", "t.co/"]
                .iter()
                .any(|h| rest.starts_with(h));
            let found = if google {
                Some((0, "Google"))
            } else if apple {
                Some((1, "Apple"))
            } else if other {
                Some((2, "the link's owner"))
            } else {
                None
            };
            if let Some((rank, who)) = found {
                let now = match owner {
                    Some("Google") => 0,
                    Some("Apple") => 1,
                    Some(_) => 2,
                    None => 3,
                };
                if rank < now {
                    owner = Some(who);
                }
            }
        }
    }
    owner
}

/// The first link in some shared text ("Aitkenvale https://maps.app.goo.gl/abc").
pub fn first_link(text: &str) -> Option<String> {
    let mut best: Option<usize> = None;
    for scheme in ["https://", "http://"] {
        if let Some(p) = text.find(scheme) {
            best = Some(best.map_or(p, |b| b.min(p)));
        }
    }
    let p = best?;
    let rest = text.get(p..)?;
    let end = rest
        .find(|c: char| c.is_whitespace() || matches!(c, '<' | '>' | '"'))
        .unwrap_or(rest.len());
    let link = rest.get(..end)?;
    if link == "https://" || link == "http://" {
        None
    } else {
        Some(link.to_string())
    }
}

/// The address a short link is opened at: always https (an http link is opened as https).
pub fn lookup_start(link: &str) -> String {
    let url = link.trim();
    if url.starts_with("https://") {
        url.to_string()
    } else {
        url.replacen("http://", "https://", 1)
    }
}

/// A spot written in a map page: its meta tags, or the first precise coordinates in it.
pub fn from_page(html: &str) -> Option<Spot> {
    let t = decode(&html.replace("&amp;", "&"));
    let s = t.as_bytes();
    for marker in ["place:location:latitude", "og:latitude"] {
        for i in finds(s, marker) {
            let found = (|| {
                let a = lit(s, i + marker.len(), "\"")?;
                let b = skip_space(s, a);
                if b == a {
                    return None;
                }
                let a = lit(s, b, "content=\"")?;
                let (lat, e) = lat_at(s, a)?;
                let e = lit(s, e, "\"")?;
                for k in 0..=200 {
                    let at = e + k;
                    if at > s.len() {
                        break;
                    }
                    let lon = (|| {
                        let a = lit(s, at, "longitude\"")?;
                        let b = skip_space(s, a);
                        if b == a {
                            return None;
                        }
                        let a = lit(s, b, "content=\"")?;
                        let (lon, _) = lon_at(s, a)?;
                        Some(lon)
                    })();
                    if let Some(lon) = lon {
                        return Some((lat, lon));
                    }
                }
                None
            })();
            if let Some(p) = ok(found) {
                return Some(p);
            }
        }
    }
    let precise = |s: &[u8], i: usize, between: &dyn Fn(&[u8], usize) -> Option<usize>| {
        let (lat, e) = lat_at(s, i)?;
        let lat_text = std::str::from_utf8(s.get(i..e)?).ok()?;
        let b = between(s, e)?;
        let (lon, _) = lon_at(s, b)?;
        if geo::valid(lat, lon) && lat_text.contains('.') && lat.abs() + lon.abs() > 0.5 {
            Some((lat, lon))
        } else {
            None
        }
    };
    let lists: [(&[&str], &Between); 5] = [
        (&["!3d"], &|s, e| lit(s, e, "!4d")),
        (&["center="], &sep),
        (&["@"], &|s, e| lit(s, e, ",")),
        (&["?coordinate=", "&coordinate="], &sep),
        (&["?ll=", "&ll="], &sep),
    ];
    for (markers, between) in lists {
        let mut hits: Vec<(usize, Spot)> = Vec::new();
        for m in markers {
            for i in finds(s, m) {
                if let Some(p) = precise(s, i + m.len(), between) {
                    hits.push((i, p));
                }
            }
        }
        hits.sort_by_key(|(i, _)| *i);
        if let Some((_, p)) = hits.first() {
            return Some(*p);
        }
    }
    None
}

/// A name in a shared place, if there is one: "geo:…(Home)", Google's `/place/Palm+Island/`, Apple's `q=` or
/// `name=`, or the words shared before the link ("Hinchinbrook https://…").
pub fn label(text: &str) -> Option<String> {
    let t = decode(text);
    if let Some(open) = t.find('(') {
        let mut start = Some(open);
        while let Some(o) = start {
            let rest = t.get(o + 1..).unwrap_or_default();
            if let Some(close) = rest.find(')') {
                let inner = rest.get(..close).unwrap_or_default();
                let n = inner.chars().count();
                if (1..=60).contains(&n) {
                    let name = inner.trim();
                    if !name.is_empty() {
                        return Some(name.to_string());
                    }
                    break;
                }
            }
            start = t.get(o + 1..).and_then(|r| r.find('(')).map(|p| p + o + 1);
        }
    }
    if let Some(p) = text.find("/maps/place/") {
        let rest = text.get(p + "/maps/place/".len()..).unwrap_or_default();
        let part: String = rest
            .chars()
            .take_while(|c| !matches!(c, '/' | '@' | '?'))
            .take(60)
            .collect();
        if part.chars().count() >= 2 {
            let name = decode(&part.replace('+', " ")).trim().to_string();
            if !name.is_empty() && parse(&name).is_none() {
                return Some(name);
            }
        }
    }
    if let Some(p) = text.find("maps.apple.com/") {
        let rest = text.get(p + "maps.apple.com/".len()..).unwrap_or_default();
        let run: &str = rest
            .split(|c: char| c.is_whitespace())
            .next()
            .unwrap_or_default();
        let mut found: Vec<String> = Vec::new();
        for (i, c) in run.char_indices() {
            if c != '?' && c != '&' {
                continue;
            }
            let after = run.get(i + 1..).unwrap_or_default();
            for k in ["q=", "name="] {
                if let Some(v) = after.strip_prefix(k) {
                    let value: String = v
                        .chars()
                        .take_while(|c| !matches!(c, '&' | '#') && !c.is_whitespace())
                        .take(80)
                        .collect();
                    if value.chars().count() >= 2 {
                        found.push(value);
                    }
                }
            }
        }
        if let Some(v) = found.last() {
            let name = decode(&v.replace('+', " ")).trim().to_string();
            if !name.is_empty()
                && parse(&name).is_none()
                && !name.eq_ignore_ascii_case("Dropped Pin")
            {
                return Some(name);
            }
        }
    }
    let before = text.split("http").next().unwrap_or_default().trim();
    let first = before.lines().next().map(str::trim)?;
    let n = first.encode_utf16().count();
    if (2..=60).contains(&n) && parse(first).is_none() {
        Some(first.to_string())
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn near(expected: Spot, got: Option<Spot>, within: f64) {
        let g = got.unwrap_or((999.0, 999.0));
        assert!(
            (g.0 - expected.0).abs() <= within && (g.1 - expected.1).abs() <= within,
            "wanted {expected:?}, got {got:?}"
        );
    }

    fn n(expected: Spot, text: &str) {
        near(expected, parse(text), 0.001);
    }

    #[test]
    fn coordinates() {
        n((-19.26, 146.82), "-19.26, 146.82");
        n((-19.26, 146.82), "-19.26 146.82");
        n((-19.26, 146.82), "19.26 S, 146.82 E");
        n((-19.26, 146.82), "19.26°S 146.82°E");
        n((51.5, -0.12), "51.5 N 0.12 W");
        assert_eq!(parse("Aitkenvale"), None);
        assert_eq!(parse("0, 0"), None);
        assert_eq!(parse("123, 456"), None);
        assert_eq!(parse(""), None);
        assert_eq!(parse("%zz -19.26"), None);
    }

    #[test]
    fn geo_links() {
        n((-19.26, 146.82), "geo:-19.26,146.82?z=12");
        n((-19.26, 146.82), "geo:0,0?q=-19.26,146.82(Home)");
        n((-19.26, 146.82), "geo:0,0?q=-19.26%2C146.82(Aitkenvale)");
        assert_eq!(
            label("geo:0,0?q=-19.26,146.82(Home)").as_deref(),
            Some("Home")
        );
    }

    #[test]
    fn google() {
        n(
            (-27.47, 153.02),
            "https://www.google.com/maps/place/Brisbane/@-27.47,153.02,12z",
        );
        n(
            (-27.4698, 153.0251),
            "https://www.google.com/maps/place/Brisbane/@-27.3,152.9,10z/data=!3m1!4b1!4m6!3m5!1s0x0:0x0!8m2!3d-27.4698!4d153.0251",
        );
        n(
            (-33.8688, 151.2093),
            "https://maps.google.com/?q=-33.8688,151.2093",
        );
        n(
            (-33.8688, 151.2093),
            "https://www.google.com/maps/search/?api=1&query=-33.8688%2C151.2093",
        );
        n(
            (-33.8688, 151.2093),
            "https://www.google.com/maps/dir//-33.8688,151.2093",
        );
        n(
            (-33.8688, 151.2093),
            "https://www.google.com/maps/search/-33.8688,+151.2093",
        );
    }

    #[test]
    fn apple() {
        n(
            (-19.26, 146.82),
            "https://maps.apple.com/?ll=-19.26,146.82&q=Dropped%20Pin",
        );
        n(
            (-19.26, 146.82),
            "https://maps.apple.com/place?coordinate=-19.26,146.82&name=Home",
        );
        n(
            (-19.26, 146.82),
            "https://maps.apple.com/?address=Aitkenvale&sll=-19.26,146.82",
        );
        n(
            (-19.26, 146.82),
            "http://maps.apple.com/?daddr=-19.26,146.82",
        );
    }

    #[test]
    fn open_street_map() {
        n(
            (-27.4698, 153.0251),
            "https://www.openstreetmap.org/#map=12/-27.4698/153.0251",
        );
        n(
            (-19.26, 146.82),
            "https://www.openstreetmap.org/?mlat=-19.26&mlon=146.82#map=15/-19.26/146.82",
        );
        near((-19.26, 146.82), parse("https://osm.org/go/vJBpb_Qb"), 0.01);
        near(
            (-27.4698, 153.0251),
            parse("https://osm.org/go/ueD2VmL?m="),
            0.05,
        );
    }

    #[test]
    fn other_apps() {
        n(
            (-19.26, 146.82),
            "https://waze.com/ul?ll=-19.26%2C146.82&navigate=yes",
        );
        n(
            (-19.26, 146.82),
            "https://www.waze.com/live-map/directions?to=ll.-19.26%2C146.82",
        );
        n((-19.26, 146.82), "https://waze.com/ul/hrk86kvz43");
        n(
            (-19.26, 146.82),
            "https://www.bing.com/maps?cp=-19.26~146.82&lvl=11",
        );
        n(
            (-19.26, 146.82),
            "https://share.here.com/l/-19.26,146.82,Home",
        );
        n(
            (-19.26, 146.82),
            "https://wego.here.com/?map=-19.26,146.82,15,normal",
        );
        n(
            (-19.26, 146.82),
            "https://osmand.net/map?pin=-19.26,146.82#15/-19.26/146.82",
        );
        n(
            (-19.26, 146.82),
            "https://osmand.net/go.html?lat=-19.26&lon=146.82&z=15",
        );
        n((-19.26, 146.82), "ge0://ofGCWn9gn_/Home");
        n((-33.8688, 151.2093), "https://omaps.app/odO_iNNuqB/Sydney");
        n(
            (-33.8688, 151.2093),
            "Sydney https://comaps.at/odO_iNNuqB/Sydney",
        );
    }

    #[test]
    fn short_links_need_a_look() {
        assert_eq!(
            needs_lookup("https://maps.app.goo.gl/AbCdEf123"),
            Some("Google")
        );
        assert_eq!(
            needs_lookup("Aitkenvale\nhttps://maps.app.goo.gl/AbCdEf123"),
            Some("Google")
        );
        assert_eq!(needs_lookup("https://maps.apple/p/AbCdEf"), Some("Apple"));
        assert_eq!(needs_lookup("https://bit.ly/x1"), Some("the link's owner"));
        assert_eq!(
            needs_lookup("https://maps.apple.com/?ll=-19.26,146.82"),
            None
        );
        assert_eq!(needs_lookup("hello"), None);
        assert_eq!(
            first_link("Aitkenvale https://maps.app.goo.gl/AbCdEf123").as_deref(),
            Some("https://maps.app.goo.gl/AbCdEf123")
        );
        assert_eq!(first_link("nothing here"), None);
        assert_eq!(
            lookup_start("http://goo.gl/maps/x"),
            "https://goo.gl/maps/x"
        );
        assert_eq!(
            label("Aitkenvale\nhttps://maps.app.goo.gl/AbCdEf123").as_deref(),
            Some("Aitkenvale")
        );
        assert_eq!(
            label("https://www.google.com/maps/place/Palm+Island/@-18.73,146.58,13z").as_deref(),
            Some("Palm Island")
        );
        assert_eq!(
            label("https://maps.apple.com/?ll=-20.07,146.26&q=Charters%20Towers").as_deref(),
            Some("Charters Towers")
        );
        assert_eq!(
            label("https://maps.apple.com/?ll=-19.26,146.82&q=Dropped%20Pin"),
            None
        );
        assert_eq!(label("https://maps.apple.com/?q=-19.26,146.82"), None);
    }

    #[test]
    fn pages() {
        near(
            (-19.26, 146.82),
            from_page(
                r#"<meta property="place:location:latitude" content="-19.26"><meta property="place:location:longitude" content="146.82">"#,
            ),
            0.001,
        );
        near(
            (-19.26, 146.82),
            from_page(
                r#"<a href="https://maps.google.com/maps/api/staticmap?center=-19.26%2C146.82&amp;zoom=15">"#,
            ),
            0.001,
        );
        assert_eq!(from_page("<script>var a = foo@2,3;</script>"), None);
    }
}
