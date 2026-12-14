//! Times in a place's own time zone, shown in the region's 12 or 24-hour clock (0.20.4's `Words.time`, `hour`,
//! `weekday`, `ago` and `clock`), with `jiff` and its bundled time zone database.

use jiff::tz::TimeZone;
use jiff::Timestamp;

use crate::words::fill;

/// A time zone by its name ("Australia/Brisbane"), from the bundled database; `None` for an unknown name.
pub fn zone(name: &str) -> Option<TimeZone> {
    TimeZone::get(name).ok()
}

/// A place's zone, or UTC when it has none or an unknown one.
pub fn zone_or_utc(name: Option<&str>) -> TimeZone {
    name.and_then(zone).unwrap_or(TimeZone::UTC)
}

/// The civil date and time of `at` (ms) in `tz`.
pub fn civil(at: i64, tz: &TimeZone) -> Option<jiff::civil::DateTime> {
    Timestamp::from_millisecond(at)
        .ok()
        .map(|t| tz.to_datetime(t))
}

/// Midnight at the start of `day` in `tz` (ms).
pub fn midnight(day: jiff::civil::Date, tz: &TimeZone) -> Option<i64> {
    day.to_zoned(tz.clone())
        .ok()
        .map(|z| z.timestamp().as_millisecond())
}

/// The start of today (ms) in `tz` at `now`.
pub fn start_of_day(now: i64, tz: &TimeZone) -> Option<i64> {
    midnight(civil(now, tz)?.date(), tz)
}

/// An ISO time ("2020-12-24T07:51:01Z" or with an offset) as ms.
pub fn instant(s: &str) -> Option<i64> {
    s.trim()
        .parse::<Timestamp>()
        .ok()
        .map(|t| t.as_millisecond())
}

fn twelve(h: i8) -> i8 {
    if h % 12 == 0 {
        12
    } else {
        h % 12
    }
}

/// "3:40 pm" or "15:40".
pub fn time(at: i64, tz: &TimeZone, h24: bool) -> String {
    let Some(d) = civil(at, tz) else {
        return String::new();
    };
    if h24 {
        format!("{:02}:{:02}", d.hour(), d.minute())
    } else {
        format!(
            "{}:{:02} {}",
            twelve(d.hour()),
            d.minute(),
            if d.hour() < 12 { "am" } else { "pm" }
        )
    }
}

/// "3 pm" or "15:00", for hour labels.
pub fn hour(at: i64, tz: &TimeZone, h24: bool) -> String {
    let Some(d) = civil(at, tz) else {
        return String::new();
    };
    if h24 {
        format!("{:02}:{:02}", d.hour(), d.minute())
    } else {
        format!(
            "{} {}",
            twelve(d.hour()),
            if d.hour() < 12 { "am" } else { "pm" }
        )
    }
}

/// A time of day from minutes after midnight: "6:30 am" or "06:30".
pub fn clock(minutes: i64, h24: bool) -> String {
    let h = (minutes / 60).rem_euclid(24);
    let m = minutes.rem_euclid(60);
    if h24 {
        format!("{h:02}:{m:02}")
    } else {
        let hh = if h % 12 == 0 { 12 } else { h % 12 };
        format!("{hh}:{m:02} {}", if h < 12 { "am" } else { "pm" })
    }
}

const DAYS: [&str; 7] = [
    "Monday",
    "Tuesday",
    "Wednesday",
    "Thursday",
    "Friday",
    "Saturday",
    "Sunday",
];
const MONTHS: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];

/// "Tue 15", or long: "Tuesday 15 December".
pub fn weekday(at: i64, tz: &TimeZone, long: bool) -> String {
    let Some(d) = civil(at, tz) else {
        return String::new();
    };
    let i = d.weekday().to_monday_zero_offset() as usize;
    let day = DAYS.get(i).copied().unwrap_or_default();
    if long {
        let month = MONTHS
            .get((d.month() as usize).saturating_sub(1))
            .copied()
            .unwrap_or_default();
        format!("{day} {} {month}", d.day())
    } else {
        format!("{} {}", day.get(..3).unwrap_or_default(), d.day())
    }
}

/// "Updated just now", "Updated 8 min ago", "Updated 3 hr ago", "Updated 2 days ago".
pub fn ago(at: i64, now: i64) -> String {
    let mins = ((now - at) / 60_000).max(0);
    if mins < 1 {
        fill("w_updated_now", &[])
    } else if mins < 60 {
        fill("w_updated_min", &[&mins.to_string()])
    } else if mins < 48 * 60 {
        fill("w_updated_hr", &[&(mins / 60).to_string()])
    } else {
        fill("w_updated_days", &[&(mins / 1440).to_string()])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn times_in_a_zone() {
        let bne = zone("Australia/Brisbane").unwrap();
        let at = instant("2026-12-14T05:40:00Z").unwrap();
        assert_eq!(time(at, &bne, false), "3:40 pm");
        assert_eq!(time(at, &bne, true), "15:40");
        assert_eq!(hour(at, &bne, false), "3 pm");
        assert_eq!(weekday(at, &bne, false), "Mon 14");
        assert_eq!(weekday(at, &bne, true), "Monday 14 December");
        assert_eq!(instant("2026-12-14T15:40:00+10:00"), Some(at));
        assert_eq!(instant("nope"), None);
        assert!(zone("Not/AZone").is_none());
        let mid = start_of_day(at, &bne).unwrap();
        assert_eq!(instant("2026-12-13T14:00:00Z"), Some(mid));
    }

    #[test]
    fn clock_and_ago() {
        assert_eq!(clock(390, false), "6:30 am");
        assert_eq!(clock(390, true), "06:30");
        assert_eq!(clock(720, false), "12:00 pm");
        assert_eq!(clock(5, false), "12:05 am");
        assert_eq!(ago(0, 30_000), "Updated just now");
        assert_eq!(ago(0, 8 * 60_000), "Updated 8 min ago");
        assert_eq!(ago(0, 3 * 3_600_000), "Updated 3 hr ago");
        assert_eq!(ago(0, 72 * 3_600_000), "Updated 3 days ago");
        assert_eq!(ago(10, 0), "Updated just now");
    }
}
