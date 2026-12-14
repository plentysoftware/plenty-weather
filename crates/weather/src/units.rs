//! The units things are shown in (0.20.4's `Units.kt`). Temperature, rain and visibility follow Settings › Format
//! (Plenty Core's region: °C or °F, metric or imperial). Wind and pressure have more choices, so they're Weather's
//! own (`unit_wind`, `unit_pressure`), each following Format while "" (the default).

use crate::json::{fixed, round};
use crate::words::{fill, w};

/// Celsius.
pub const C: &str = "c";
/// Fahrenheit.
pub const F: &str = "f";
/// km/h.
pub const KMH: &str = "kmh";
/// m/s.
pub const MS: &str = "ms";
/// Knots.
pub const KN: &str = "kn";
/// mph.
pub const MPH: &str = "mph";
/// Beaufort.
pub const BFT: &str = "bft";
/// Millimetres.
pub const MM: &str = "mm";
/// Inches.
pub const IN: &str = "in";
/// Hectopascals.
pub const HPA: &str = "hpa";
/// Inches of mercury.
pub const INHG: &str = "inhg";
/// Millimetres of mercury.
pub const MMHG: &str = "mmhg";
/// Kilometres.
pub const KM: &str = "km";
/// Miles.
pub const MI: &str = "mi";
/// "Follow Format".
pub const DEFAULT: &str = "";

/// Wind choices (`unit_wind`), in the page's order.
pub const WIND_CHOICES: [&str; 6] = [DEFAULT, KMH, MS, KN, MPH, BFT];
/// Pressure choices (`unit_pressure`).
pub const PRESSURE_CHOICES: [&str; 4] = [DEFAULT, HPA, INHG, MMHG];

/// The units to show things in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Units {
    /// "c" or "f".
    pub temp: &'static str,
    /// "kmh", "ms", "kn", "mph" or "bft".
    pub wind: &'static str,
    /// "mm" or "in".
    pub rain: &'static str,
    /// "hpa", "inhg" or "mmhg".
    pub pressure: &'static str,
    /// "km" or "mi".
    pub distance: &'static str,
}

impl Default for Units {
    fn default() -> Self {
        Units {
            temp: C,
            wind: KMH,
            rain: MM,
            pressure: HPA,
            distance: KM,
        }
    }
}

fn known(list: &[&'static str], v: &str) -> Option<&'static str> {
    list.iter().copied().find(|x| *x == v && !x.is_empty())
}

impl Units {
    /// The units from Format (`metric`, `fahrenheit`) and Weather's wind and pressure choices ("" follows Format).
    pub fn pick(metric: bool, fahrenheit: bool, wind: &str, pressure: &str) -> Units {
        Units {
            temp: if fahrenheit { F } else { C },
            wind: known(&WIND_CHOICES, wind).unwrap_or(if metric { KMH } else { MPH }),
            rain: if metric { MM } else { IN },
            pressure: known(&PRESSURE_CHOICES, pressure).unwrap_or(if metric { HPA } else { INHG }),
            distance: if metric { KM } else { MI },
        }
    }

    /// The temperature as a whole number in the chosen unit.
    pub fn temp_value(&self, c: Option<f64>) -> Option<i64> {
        c.map(|c| {
            round(if self.temp == F {
                c * 9.0 / 5.0 + 32.0
            } else {
                c
            })
        })
    }

    /// "31°", or "–".
    pub fn temp(&self, c: Option<f64>) -> String {
        self.temp_value(c)
            .map_or_else(|| w("w_no_value"), |t| format!("{t}°"))
    }

    /// Just the number, for the big reading on the top bar.
    pub fn temp_number(&self, c: Option<f64>) -> String {
        self.temp_value(c)
            .map_or_else(|| w("w_no_value"), |t| t.to_string())
    }

    /// "24 km/h", "6.7 m/s", "13 kn", "15 mph", "Force 4".
    pub fn wind(&self, kmh: Option<f64>) -> String {
        let Some(kmh) = kmh else {
            return w("w_no_value");
        };
        match self.wind {
            MS => format!("{} m/s", fixed(kmh / 3.6, 1)),
            KN => format!("{} kn", round(kmh / 1.852)),
            MPH => format!("{} mph", round(kmh / 1.609344)),
            BFT => fill("w_force", &[&beaufort(kmh).to_string()]),
            _ => format!("{} km/h", round(kmh)),
        }
    }

    /// "0.4 mm", "12 mm", "0.02 in".
    pub fn rain(&self, mm: Option<f64>) -> String {
        let Some(mm) = mm else {
            return w("w_no_value");
        };
        if self.rain == IN {
            format!("{} in", fixed(mm / 25.4, 2))
        } else if mm < 10.0 && mm != round(mm) as f64 {
            format!("{} mm", fixed(mm, 1))
        } else {
            format!("{} mm", round(mm))
        }
    }

    /// "1–5 mm", "up to 2 mm", or "" when there's no rain expected.
    pub fn rain_range(&self, min: Option<f64>, max: Option<f64>) -> String {
        if min.is_none() && max.is_none() {
            return String::new();
        }
        if max.unwrap_or(0.0) <= 0.0 {
            return String::new();
        }
        match min {
            None => fill("w_up_to", &[&self.rain(max)]),
            Some(m) if m <= 0.0 => fill("w_up_to", &[&self.rain(max)]),
            Some(m) if Some(m) == max => self.rain(Some(m)),
            Some(m) => {
                if self.rain == IN {
                    format!("{}–{}", fixed(m / 25.4, 2), self.rain(max))
                } else {
                    format!("{}–{}", round(m), self.rain(max))
                }
            }
        }
    }

    /// "1008 hPa", "29.77 inHg", "756 mmHg".
    pub fn pressure(&self, hpa: Option<f64>) -> String {
        let Some(hpa) = hpa else {
            return w("w_no_value");
        };
        match self.pressure {
            INHG => format!("{} inHg", fixed(hpa * 0.02953, 2)),
            MMHG => format!("{} mmHg", round(hpa * 0.750062)),
            _ => format!("{} hPa", round(hpa)),
        }
    }

    /// "4.5 km", "10+ km", "2.8 mi", "10+ mi".
    pub fn distance(&self, km: Option<f64>) -> String {
        let Some(km) = km else {
            return w("w_no_value");
        };
        if self.distance == MI {
            if km >= 16.0 {
                w("w_10_plus_mi")
            } else {
                format!("{} mi", fixed(km / 1.609344, 1))
            }
        } else if km >= 10.0 {
            w("w_10_plus_km")
        } else {
            format!("{} km", fixed(km, 1))
        }
    }
}

/// The Beaufort force for a wind in km/h.
pub fn beaufort(kmh: f64) -> i64 {
    const LIMITS: [f64; 12] = [
        1.0, 6.0, 12.0, 20.0, 29.0, 39.0, 50.0, 62.0, 75.0, 89.0, 103.0, 118.0,
    ];
    LIMITS
        .iter()
        .position(|l| kmh < *l)
        .map_or(12, |i| i as i64)
}

/// A unit's name on the Weather units page ("km/h", "Knots", "Beaufort", "hPa"…).
pub fn name(unit: &str) -> String {
    w(match unit {
        KMH => "w_opt_kmh",
        MS => "w_opt_ms",
        KN => "w_opt_kn",
        MPH => "w_opt_mph",
        BFT => "w_opt_bft",
        HPA => "w_opt_hpa",
        INHG => "w_opt_inhg",
        MMHG => "w_opt_mmhg",
        _ => return unit.to_string(),
    })
}

/// "From Format: km/h": the first choice on the page, saying what Format gives.
pub fn follow_format(metric: bool, wind: bool) -> String {
    let shown = match (wind, metric) {
        (true, true) => KMH,
        (true, false) => MPH,
        (false, true) => HPA,
        (false, false) => INHG,
    };
    fill("w_follow_format", &[&name(shown)])
}

/// What Format should be set to from Weather's very old unit choices (`unit_temp` "c"/"f", `unit_rain` "mm"/"in",
/// `unit_distance` "km"/"mi"), when Format hasn't been set (0.20.4's `Units.moved`): (temperature, units).
pub fn moved_to_format(
    temp: &str,
    rain: &str,
    distance: &str,
    format_temp: &str,
    format_units: &str,
) -> (Option<String>, Option<String>) {
    let t = if format_temp.is_empty() && (temp == C || temp == F) {
        Some(temp.to_string())
    } else {
        None
    };
    let imperial = [rain == IN, distance == MI];
    let metric = [rain == MM, distance == KM];
    let u = if !format_units.is_empty() {
        None
    } else if imperial.iter().any(|x| *x) && !metric.iter().any(|x| *x) {
        Some("imperial".to_string())
    } else if metric.iter().any(|x| *x) && !imperial.iter().any(|x| *x) {
        Some("metric".to_string())
    } else {
        None
    };
    (t, u)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts() {
        let m = Units::default();
        assert_eq!(m.temp(Some(31.2)), "31°");
        assert_eq!(m.wind(Some(24.0)), "24 km/h");
        assert_eq!(m.pressure(Some(1008.3)), "1008 hPa");
        assert_eq!(m.distance(Some(24.0)), "10+ km");
        assert_eq!(m.distance(Some(4.46)), "4.5 km");
        assert_eq!(m.temp(None), "–");
        assert_eq!(m.temp_number(Some(-0.5)), "0");
        assert_eq!(m.rain(Some(0.4)), "0.4 mm");
        assert_eq!(m.rain(Some(12.4)), "12 mm");
        assert_eq!(m.rain(Some(3.0)), "3 mm");
        let i = Units {
            temp: F,
            wind: MPH,
            rain: IN,
            pressure: INHG,
            distance: MI,
        };
        assert_eq!(i.temp(Some(31.0)), "88°");
        assert_eq!(i.wind(Some(24.0)), "15 mph");
        assert_eq!(i.rain(Some(25.4)), "1.00 in");
        assert_eq!(i.pressure(Some(1008.0)), "29.77 inHg");
        assert_eq!(i.distance(Some(20.0)), "10+ mi");
        assert_eq!(i.distance(Some(8.0)), "5.0 mi");
        let b = Units {
            wind: BFT,
            ..Units::default()
        };
        assert_eq!(b.wind(Some(24.0)), "Force 4");
        assert_eq!(b.wind(Some(200.0)), "Force 12");
        let s = Units {
            wind: MS,
            pressure: MMHG,
            ..Units::default()
        };
        assert_eq!(s.wind(Some(36.0)), "10.0 m/s");
        assert_eq!(s.pressure(Some(1013.0)), "760 mmHg");
        let k = Units {
            wind: KN,
            ..Units::default()
        };
        assert_eq!(k.wind(Some(37.04)), "20 kn");
    }

    #[test]
    fn rain_ranges() {
        let m = Units::default();
        assert_eq!(m.rain_range(Some(0.0), Some(0.0)), "");
        assert_eq!(m.rain_range(Some(0.0), Some(2.0)), "up to 2 mm");
        assert_eq!(m.rain_range(None, Some(0.4)), "up to 0.4 mm");
        assert_eq!(m.rain_range(Some(1.0), Some(5.0)), "1–5 mm");
        assert_eq!(m.rain_range(Some(2.0), Some(2.0)), "2 mm");
        assert_eq!(m.rain_range(None, None), "");
        let i = Units {
            rain: IN,
            ..Units::default()
        };
        assert_eq!(i.rain_range(Some(1.0), Some(5.0)), "0.04–0.20 in");
    }

    #[test]
    fn follows_format() {
        let m = Units::pick(true, false, "", "");
        assert_eq!(
            (m.temp, m.wind, m.rain, m.pressure, m.distance),
            (C, KMH, MM, HPA, KM)
        );
        let i = Units::pick(false, true, "", "");
        assert_eq!(
            (i.temp, i.wind, i.rain, i.pressure, i.distance),
            (F, MPH, IN, INHG, MI)
        );
        let mixed = Units::pick(true, true, KN, MMHG);
        assert_eq!(
            (mixed.temp, mixed.wind, mixed.rain, mixed.pressure),
            (F, KN, MM, MMHG)
        );
        assert_eq!(Units::pick(true, false, "furlongs", "").wind, KMH);
        assert_eq!(follow_format(true, true), "From Format: km/h");
        assert_eq!(follow_format(false, false), "From Format: inHg");
        assert_eq!(name(KN), "Knots");
    }

    #[test]
    fn old_choices_move_to_format_once() {
        let s = |a: &str| Some(a.to_string());
        assert_eq!(moved_to_format("f", "", "", "", ""), (s("f"), None));
        assert_eq!(
            moved_to_format("f", "in", "mi", "c", "metric"),
            (None, None)
        );
        assert_eq!(
            moved_to_format("", "in", "mi", "", ""),
            (None, s("imperial"))
        );
        assert_eq!(moved_to_format("", "mm", "", "", ""), (None, s("metric")));
        assert_eq!(moved_to_format("", "in", "km", "", ""), (None, None));
        assert_eq!(moved_to_format("", "", "", "", ""), (None, None));
    }
}
