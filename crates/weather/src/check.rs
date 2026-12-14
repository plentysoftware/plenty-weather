//! The connection check (0.20.4's `ConnectionCheck`) and the plain words for a failed request (0.20.4's `Net.why`):
//! each service Weather uses, asked for the place showing, with how long each took. The requests go through Plenty
//! Core; this says what to ask and how to say what happened.

use crate::forecast::CALL_SECONDS;
use crate::json::fixed;
use crate::place::Place;
use crate::settings::Settings;
use crate::words::{fill, w};
use crate::{bom, geo, openmeteo};

/// An answer slower than this (ms) is slow.
pub const SLOW_MS: i64 = 4000;
/// The Internet check's own time limit (seconds).
pub const INTERNET_SECONDS: u64 = 10;

/// One service in the check, in its order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Service {
    /// Can the phone reach the internet at all.
    Internet,
    /// BOM's forecasts.
    BomForecasts,
    /// BOM's place for a point.
    BomLookup,
    /// Open-Meteo's forecast.
    OpenMeteo,
    /// Open-Meteo's air quality.
    Air,
    /// BOM's radar server (FTP).
    Radar,
    /// The phone's location.
    Location,
}

impl Service {
    /// All seven, in order.
    pub const ALL: [Service; 7] = [
        Service::Internet,
        Service::BomForecasts,
        Service::BomLookup,
        Service::OpenMeteo,
        Service::Air,
        Service::Radar,
        Service::Location,
    ];

    fn key(self) -> &'static str {
        match self {
            Service::Internet => "w_check_internet",
            Service::BomForecasts => "w_check_bom_forecasts",
            Service::BomLookup => "w_check_bom_lookup",
            Service::OpenMeteo => "w_check_open_meteo",
            Service::Air => "w_check_air",
            Service::Radar => "w_check_radar",
            Service::Location => "w_check_location",
        }
    }

    /// Its name ("BOM forecasts").
    pub fn name(self) -> String {
        w(self.key())
    }

    /// What it is ("The Bureau of Meteorology's forecast service").
    pub fn what(self) -> String {
        w(&format!("{}_what", self.key()))
    }

    /// The https address it asks, for the services that are a web request (radar and location aren't).
    pub fn url(self, place: Option<&Place>, s: &Settings) -> Option<String> {
        let (lat, lon) = place.map_or((-19.26, 146.82), |p| (p.lat, p.lon));
        let gh = place
            .and_then(|p| p.geohash.clone())
            .unwrap_or_else(|| geo::geohash(lat, lon, 6));
        match self {
            Service::Internet => Some(openmeteo::INTERNET_CHECK_URL.into()),
            Service::BomForecasts => Some(bom::daily_url(&gh)),
            Service::BomLookup => Some(bom::nearest_url(lat, lon)),
            Service::OpenMeteo => Some(openmeteo::forecast_url(
                &s.open_meteo(),
                lat,
                lon,
                &s.text("om_model"),
            )),
            Service::Air => Some(openmeteo::air_url(&s.open_meteo(), lat, lon)),
            Service::Radar | Service::Location => None,
        }
    }
}

/// The check's first line: "Asks each service Weather uses, for Cairns, …" (Townsville when there's no place).
pub fn intro(place: Option<&Place>) -> String {
    fill(
        "w_check_intro",
        &[place.map_or("Townsville", |p| p.name.as_str())],
    )
}

/// "850 ms" or "1.2 s".
pub fn seconds(ms: i64) -> String {
    if ms < 1000 {
        fill("w_check_ms", &[&ms.to_string()])
    } else {
        fill("w_check_s", &[&fixed(ms as f64 / 1000.0, 1)])
    }
}

/// How one service went.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Outcome {
    /// Which.
    pub service: Service,
    /// How long (ms).
    pub ms: i64,
    /// What went wrong, in words, or `None` when it answered.
    pub problem: Option<String>,
}

impl Outcome {
    /// The mark: ✓ quick, ! slow, ✕ failed.
    pub fn mark(&self) -> &'static str {
        match (&self.problem, self.ms > SLOW_MS) {
            (None, false) => "✓",
            (None, true) => "!",
            (Some(_), _) => "✕",
        }
    }

    /// The line under its name: "1.2 s", "5.1 s · slow", or "Not found (404) · 300 ms".
    pub fn detail(&self) -> String {
        match &self.problem {
            None if self.ms > SLOW_MS => format!("{}{}", seconds(self.ms), w("w_check_slow_mark")),
            None => seconds(self.ms),
            Some(p) => format!("{p} · {}", seconds(self.ms)),
        }
    }

    /// For Copy results: "ok (850 ms)" or "Not found (404) (300 ms)".
    pub fn result(&self) -> String {
        match &self.problem {
            None => fill("w_check_ok", &[&self.ms.to_string()]),
            Some(p) => fill("w_check_problem", &[p, &self.ms.to_string()]),
        }
    }
}

/// The summary under the list: some failed, some slow, or all good.
pub fn summary(outcomes: &[Outcome]) -> String {
    if outcomes.iter().any(|o| o.problem.is_some()) {
        w("w_check_some_failed")
    } else if outcomes.iter().any(|o| o.ms > SLOW_MS) {
        w("w_check_slow")
    } else {
        w("w_check_all_good")
    }
}

/// What Copy results copies.
pub fn report(version: &str, android: &str, outcomes: &[Outcome]) -> String {
    let mut s = format!("Plenty Weather {version} connection check, Android {android}\n");
    for svc in Service::ALL {
        let r = outcomes
            .iter()
            .find(|o| o.service == svc)
            .map_or_else(|| "not finished".to_string(), Outcome::result);
        s.push_str(&format!("{}: {r}\n", svc.name()));
    }
    s
}

/// The radar line's own outcomes: no radar near, or reached with nothing in the listing.
pub fn radar_problem(radar_name: Option<&str>, pictures: usize) -> Option<String> {
    match radar_name {
        None => Some(w("w_check_no_radar")),
        Some(n) if pictures == 0 => Some(fill("w_check_radar_empty", &[n])),
        Some(_) => None,
    }
}

/// The location line's own outcome.
pub fn location_problem(allowed: bool, on: bool) -> Option<String> {
    if !allowed {
        Some(w("w_check_location_denied"))
    } else if !on {
        Some(w("w_check_location_off"))
    } else {
        None
    }
}

/// The BOM place lookup's own outcome: BOM didn't know the place.
pub fn lookup_problem(answer: &str) -> Option<String> {
    if bom::parse_search(answer).is_empty() {
        Some(w("w_check_bom_unknown"))
    } else {
        None
    }
}

/// Why a request failed, as the network piece reports it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NetError {
    /// The server answered with this status.
    Http(u16),
    /// No internet, or the name couldn't be looked up.
    NoInternet,
    /// No answer in time.
    Timeout,
    /// The secure connection failed.
    Tls,
    /// Couldn't connect.
    Connect,
    /// A redirect left https.
    Insecure,
    /// More than 4 MB.
    TooBig,
    /// Not an https address.
    NotHttps,
    /// Anything else (its own words, cut to 120 characters).
    Other(String),
}

impl NetError {
    /// In plain words.
    pub fn words(&self) -> String {
        match self {
            NetError::Http(403) => w("w_why_403"),
            NetError::Http(404) => w("w_why_404"),
            NetError::Http(429) => w("w_why_429"),
            NetError::Http(c) if (500..600).contains(c) => fill("w_why_5xx", &[&c.to_string()]),
            NetError::Http(c) => fill("w_why_http", &[&c.to_string()]),
            NetError::NoInternet => w("w_why_no_internet"),
            NetError::Timeout => fill("w_why_timeout", &[&CALL_SECONDS.to_string()]),
            NetError::Tls => w("w_why_tls"),
            NetError::Connect => w("w_why_connect"),
            NetError::Insecure => w("w_why_insecure"),
            NetError::TooBig => w("w_why_too_big"),
            NetError::NotHttps => w("w_why_https_only"),
            NetError::Other(t) if t.trim().is_empty() => w("w_why_unknown"),
            NetError::Other(t) => crate::json::take(t, 120),
        }
    }
}

/// Weather's own requests are https only (a short-link look-up too); plain http only to a Plenty Connect server on
/// the person's own network, which is Plenty Core's rule, not Weather's.
pub fn allowed_url(url: &str) -> Result<(), NetError> {
    if url.starts_with("https://") {
        Ok(())
    } else {
        Err(NetError::NotHttps)
    }
}

/// The User-Agent Weather's requests send (no id, just the app and its version).
pub fn user_agent(version: &str) -> String {
    format!("PlentyWeather/{version} (+https://apps.plentysoftware.org/weather/)")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn services() {
        let names: Vec<String> = Service::ALL.iter().map(|s| s.name()).collect();
        assert_eq!(
            names,
            vec![
                "Internet",
                "BOM forecasts",
                "BOM place lookup",
                "Open-Meteo",
                "Air quality",
                "BOM radar pictures",
                "Your location"
            ]
        );
        assert_eq!(Service::Radar.what(), "BOM's radar server (ftp.bom.gov.au)");
        let s = Settings::new();
        assert_eq!(
            Service::BomForecasts.url(None, &s).as_deref(),
            Some("https://api.weather.bom.gov.au/v1/locations/rk86kv/forecasts/daily")
        );
        assert_eq!(
            Service::Internet.url(None, &s).as_deref(),
            Some(openmeteo::INTERNET_CHECK_URL)
        );
        assert!(Service::Radar.url(None, &s).is_none());
        let cairns = Place::new("c", "Cairns", "", -16.92, 145.77);
        assert!(Service::OpenMeteo
            .url(Some(&cairns), &s)
            .unwrap()
            .contains("latitude=-16.9200"));
        assert_eq!(
            intro(Some(&cairns)),
            "Asks each service Weather uses, for Cairns, and shows how long each one took."
        );
        assert!(intro(None).contains("for Townsville,"));
    }

    #[test]
    fn outcomes_and_summary() {
        let ok = Outcome {
            service: Service::Internet,
            ms: 850,
            problem: None,
        };
        let slow = Outcome {
            service: Service::OpenMeteo,
            ms: 5100,
            problem: None,
        };
        let bad = Outcome {
            service: Service::BomForecasts,
            ms: 300,
            problem: Some(NetError::Http(404).words()),
        };
        assert_eq!(
            (ok.mark(), ok.detail(), ok.result()),
            ("✓", "850 ms".into(), "ok (850 ms)".into())
        );
        assert_eq!((slow.mark(), slow.detail()), ("!", "5.1 s · slow".into()));
        assert_eq!(
            (bad.mark(), bad.detail(), bad.result()),
            (
                "✕",
                "Not found (404) · 300 ms".into(),
                "Not found (404) (300 ms)".into()
            )
        );
        assert!(summary(std::slice::from_ref(&ok)).starts_with("Everything answered quickly."));
        assert!(summary(&[ok.clone(), slow.clone()])
            .starts_with("Everything answered, but some slowly."));
        assert!(
            summary(&[ok.clone(), slow, bad.clone()]).starts_with("Some services didn't answer.")
        );
        let r = report("0.21.0", "16", &[ok, bad]);
        assert!(r.starts_with("Plenty Weather 0.21.0 connection check, Android 16\nInternet: ok (850 ms)\nBOM forecasts: Not found (404) (300 ms)\nBOM place lookup: not finished\n"));
        assert_eq!(seconds(1234), "1.2 s");
        assert_eq!(
            radar_problem(None, 0).as_deref(),
            Some("No BOM radar near here")
        );
        assert_eq!(
            radar_problem(Some("Townsville"), 0).as_deref(),
            Some("Reached, but Townsville has no pictures just now")
        );
        assert_eq!(radar_problem(Some("Townsville"), 3), None);
        assert_eq!(
            location_problem(false, true).as_deref(),
            Some("Not allowed (only needed for My location)")
        );
        assert_eq!(
            location_problem(true, false).as_deref(),
            Some("Location is turned off on this phone")
        );
        assert_eq!(location_problem(true, true), None);
        assert_eq!(
            lookup_problem(r#"{"data":[]}"#).as_deref(),
            Some("BOM didn't know this place")
        );
    }

    #[test]
    fn reasons_in_plain_words() {
        assert!(NetError::Http(403).words().contains("403"));
        assert_eq!(
            NetError::Http(503).words(),
            "The service is having trouble (503)"
        );
        assert_eq!(NetError::Http(418).words(), "Answered 418");
        assert!(NetError::NoInternet.words().contains("internet"));
        assert_eq!(
            NetError::Timeout.words(),
            "Took too long (no answer in 15 seconds)"
        );
        assert_eq!(NetError::Other(String::new()).words(), "Unknown problem");
        assert_eq!(NetError::Other("x".repeat(200)).words().len(), 120);
        assert_eq!(
            allowed_url("http://api.open-meteo.com"),
            Err(NetError::NotHttps)
        );
        assert!(allowed_url("https://api.open-meteo.com").is_ok());
        assert_eq!(
            user_agent("0.21.0"),
            "PlentyWeather/0.21.0 (+https://apps.plentysoftware.org/weather/)"
        );
        for e in [
            NetError::Tls,
            NetError::Connect,
            NetError::Insecure,
            NetError::TooBig,
        ] {
            assert!(!e.words().starts_with("w_"));
        }
    }
}
