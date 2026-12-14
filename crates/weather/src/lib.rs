//! Plenty Weather's engine: the rules and data, with no screens and no phone calls. It keeps 0.20.4's facts
//! exactly (the record shapes, the setting keys and defaults, BOM's and Open-Meteo's addresses and answers, how the
//! sources are put together, the units, the warning rules, the radar maths, the "today" door's columns, the file
//! formats and the words). Network answers are read here as plain text or bytes; the fetching itself goes through
//! Plenty Core.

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
pub mod forecast;
pub mod ftp;
pub mod geo;
pub mod json;
pub mod maplinks;
pub mod model;
pub mod openmeteo;
pub mod place;
pub mod radar;
pub mod screen;
pub mod settings;
pub mod time;
pub mod today;
pub mod units;
pub mod warnings;
pub mod words;
