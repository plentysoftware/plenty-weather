//! Plenty Weather's engine: the rules and data, with no screens and no phone calls. It keeps 0.20.4's facts
//! exactly (the record shapes, the setting keys and defaults, BOM's and Open-Meteo's addresses and answers, how the
//! sources are put together, the units, the warning rules, the radar maths, the "today" door's columns, the file
//! formats and the words). Network answers are read here as plain text or bytes; the fetching itself goes through
//! Plenty Core.
//!
//! ```
//! use weather::{maplinks, place::Place, settings::Settings, forecast};
//!
//! // a place from a shared map link, and the requests its weather needs
//! let (lat, lon) = maplinks::parse("geo:0,0?q=-19.26,146.82(Home)").unwrap_or((0.0, 0.0));
//! let mut home = Place::new("p1", "Home", "QLD", lat, lon);
//! home.geohash = Some("rk86kvu".into());
//! let asks = forecast::requests(&home, &Settings::new());
//! assert_eq!(asks.len(), 6);
//! assert!(asks.iter().all(|r| r.url.starts_with("https://")));
//! ```

#![cfg_attr(
    test,
    allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::indexing_slicing
    )
)]

pub mod bom;
pub mod check;
pub mod data;
pub mod forecast;
pub mod ftp;
pub mod geo;
pub mod json;
pub mod maplinks;
pub mod model;
pub mod nominatim;
pub mod notify;
pub mod openmeteo;
pub mod place;
pub mod radar;
pub mod screen;
pub mod settings;
pub mod sync;
pub mod takeover;
pub mod time;
pub mod today;
pub mod units;
pub mod warnings;
pub mod words;
