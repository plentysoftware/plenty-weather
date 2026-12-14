//! Warnings as people see them: the Standard's warning card with three levels (severe, watch, information), its
//! tag word and lines, which warnings are emergencies (they may sound through Do Not Disturb), and the Alerts tab's
//! words. 0.20.4 had two looks: "major" (BOM's `warning_group_type`, or any cyclone) and the rest; the rewrite keeps
//! that split for severe and adds information for what BOM doesn't call a warning (watches, advice, alerts).

use jiff::tz::TimeZone;

use crate::model::Warning;
use crate::time;
use crate::words::{fill, w};

/// The warning card's three levels (Plenty Core's `WarningCard`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Level {
    /// The most serious: 0.20.4's red ("major", or a cyclone or tsunami).
    Severe,
    /// Any other warning: 0.20.4's amber.
    Watch,
    /// Not called a warning by BOM (a watch, advice or alert): 0.20.4's amber too.
    Information,
}

impl Level {
    /// Its word.
    pub fn words(self) -> String {
        w(match self {
            Level::Severe => "w_level_severe",
            Level::Watch => "w_level_watch",
            Level::Information => "w_level_information",
        })
    }
}

/// A warning's level.
pub fn level(x: &Warning) -> Level {
    if x.level == "major" || x.kind == "cyclone" || x.kind == "tsunami" {
        Level::Severe
    } else if format!("{} {}", x.title, x.short)
        .to_lowercase()
        .contains("warning")
    {
        Level::Watch
    } else {
        Level::Information
    }
}

/// An emergency: may sound through Do Not Disturb (0.20.4's rule: any cyclone or tsunami, or a major storm,
/// flood or fire warning).
pub fn is_emergency(x: &Warning) -> bool {
    x.kind == "cyclone"
        || x.kind == "tsunami"
        || (x.level == "major" && ["storm", "flood", "fire"].contains(&x.kind.as_str()))
}

/// The kind's word ("Storm", "Cyclone", "Warning" for anything else).
pub fn kind_words(kind: &str) -> String {
    let known = [
        "cyclone", "storm", "flood", "fire", "heat", "wind", "marine", "cold", "tsunami",
    ];
    if known.contains(&kind) {
        w(&format!("w_kind_{kind}"))
    } else {
        w("w_kind_other")
    }
}

/// What a warning card shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Card {
    /// Its level.
    pub level: Level,
    /// The tag: the kind in capitals ("STORM").
    pub tag: String,
    /// The first line (BOM's short title).
    pub title: String,
    /// The second line: the full title when it says more, and "until 4:30 pm".
    pub line: String,
    /// Spoken: "Warning: …. Opens Alerts."
    pub spoken: String,
}

/// The card for a warning on Today (times in the place's zone and the region's clock).
pub fn card(x: &Warning, tz: &TimeZone, h24: bool) -> Card {
    let until = x
        .expires
        .map(|e| fill("w_warning_until", &[&time::time(e, tz, h24)]))
        .unwrap_or_default();
    let mut parts: Vec<String> = Vec::new();
    if x.title != x.short && !x.title.trim().is_empty() {
        parts.push(x.title.clone());
    }
    if !until.is_empty() {
        parts.push(until);
    }
    Card {
        level: level(x),
        tag: kind_words(&x.kind).to_uppercase(),
        title: x.short.clone(),
        line: parts.join(" · "),
        spoken: fill("w_warning_spoken", &[&x.title]),
    }
}

/// Today shows at most this many warning cards.
pub const TODAY_MAX: usize = 3;

/// "Issued Mon 12:56 pm · until Mon 4:30 pm" (Alerts).
pub fn issued_line(x: &Warning, tz: &TimeZone, h24: bool) -> String {
    let at = |t: i64| {
        let day = time::weekday(t, tz, false);
        let day = day.split(' ').next().unwrap_or_default().to_string();
        format!("{day} {}", time::time(t, tz, h24))
    };
    match (x.issued, x.expires) {
        (Some(i), Some(e)) => fill("w_warning_issued", &[&at(i), &at(e)]),
        (Some(i), None) => fill("w_warning_issued_only", &[&at(i)]),
        (None, Some(e)) => fill("w_warning_until", &[&at(e)]),
        (None, None) => String::new(),
    }
}

/// The phase on the card's right ("New", "Update"), capitalised as shown.
pub fn phase_words(x: &Warning) -> Option<String> {
    let p = x.phase.as_deref()?.trim();
    let mut c = p.chars();
    let first = c.next()?;
    Some(first.to_uppercase().collect::<String>() + c.as_str())
}

/// "2 active for Bohle Plains · from BOM".
pub fn count_line(count: usize, place: &str) -> String {
    fill("w_alerts_count", &[&count.to_string(), place])
}

/// The words of a warning's full text, or when it couldn't be fetched.
pub fn full_text_or_problem(text: Option<String>) -> String {
    text.unwrap_or_else(|| w("w_warning_text_failed"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::time::{instant, zone};

    fn warning(title: &str, short: &str, kind: &str, level: &str) -> Warning {
        Warning {
            id: "w1".into(),
            title: title.into(),
            short: short.into(),
            kind: kind.into(),
            level: level.into(),
            ..Warning::default()
        }
    }

    #[test]
    fn three_levels() {
        assert_eq!(
            level(&warning(
                "Severe Thunderstorm Warning",
                "x",
                "storm",
                "major"
            )),
            Level::Severe
        );
        assert_eq!(
            level(&warning(
                "Tropical Cyclone Watch",
                "Cyclone Watch",
                "cyclone",
                "minor"
            )),
            Level::Severe
        );
        assert_eq!(
            level(&warning("Tsunami", "", "tsunami", "minor")),
            Level::Severe
        );
        assert_eq!(
            level(&warning(
                "Marine Wind Warning",
                "Wind Warning",
                "marine",
                "minor"
            )),
            Level::Watch
        );
        assert_eq!(
            level(&warning("Flood Watch", "Flood Watch", "flood", "minor")),
            Level::Information
        );
        assert_eq!(Level::Severe.words(), "Severe");
        assert!(Level::Severe < Level::Information);
    }

    #[test]
    fn emergencies() {
        assert!(is_emergency(&warning("", "", "cyclone", "minor")));
        assert!(is_emergency(&warning("", "", "fire", "major")));
        assert!(!is_emergency(&warning("", "", "fire", "minor")));
        assert!(!is_emergency(&warning("", "", "heat", "major")));
    }

    #[test]
    fn the_card() {
        let tz = zone("Australia/Brisbane").unwrap();
        let mut x = warning(
            "Severe Thunderstorm Warning for Townsville",
            "Severe Thunderstorm Warning",
            "storm",
            "major",
        );
        x.expires = instant("2026-12-14T06:30:00Z");
        x.issued = instant("2026-12-14T02:56:00Z");
        x.phase = Some("update".into());
        let c = card(&x, &tz, false);
        assert_eq!(c.tag, "STORM");
        assert_eq!(c.title, "Severe Thunderstorm Warning");
        assert_eq!(
            c.line,
            "Severe Thunderstorm Warning for Townsville · until 4:30 pm"
        );
        assert_eq!(
            c.spoken,
            "Warning: Severe Thunderstorm Warning for Townsville. Opens Alerts."
        );
        assert_eq!(
            issued_line(&x, &tz, false),
            "Issued Mon 12:56 pm · until Mon 4:30 pm"
        );
        assert_eq!(phase_words(&x).as_deref(), Some("Update"));
        let same = warning("Flood Watch", "Flood Watch", "other", "minor");
        let c2 = card(&same, &tz, true);
        assert_eq!((c2.tag.as_str(), c2.line.as_str()), ("WARNING", ""));
        assert_eq!(issued_line(&same, &tz, true), "");
        assert_eq!(
            count_line(2, "Bohle Plains"),
            "2 active for Bohle Plains · from BOM"
        );
        assert_eq!(kind_words("cold"), "Cold");
        assert!(full_text_or_problem(None).starts_with("Couldn't get the warning's full words"));
    }
}
