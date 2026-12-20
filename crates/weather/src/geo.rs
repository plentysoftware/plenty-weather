//! Small location sums (0.20.4's `Geo.kt`): BOM's geohashes, "is this in Australia", distances and compass points.

use crate::json::fixed;

const BASE32: &[u8; 32] = b"0123456789bcdefghjkmnpqrstuvwxyz";

/// A geohash of `length` characters (BOM's place ids are geohashes; 6 is about 1.2 km by 0.6 km).
pub fn geohash(lat: f64, lon: f64, length: usize) -> String {
    let (mut lat_min, mut lat_max) = (-90.0_f64, 90.0_f64);
    let (mut lon_min, mut lon_max) = (-180.0_f64, 180.0_f64);
    let mut out = String::new();
    let mut even = true;
    let mut bit = 0;
    let mut ch = 0usize;
    while out.len() < length {
        if even {
            let mid = (lon_min + lon_max) / 2.0;
            if lon >= mid {
                ch |= 16 >> bit;
                lon_min = mid;
            } else {
                lon_max = mid;
            }
        } else {
            let mid = (lat_min + lat_max) / 2.0;
            if lat >= mid {
                ch |= 16 >> bit;
                lat_min = mid;
            } else {
                lat_max = mid;
            }
        }
        even = !even;
        if bit < 4 {
            bit += 1;
        } else {
            out.push(char::from(BASE32.get(ch).copied().unwrap_or(b'0')));
            bit = 0;
            ch = 0;
        }
    }
    out
}

/// The middle of a geohash (BOM's place ids, Waze short links). An unknown character counts as "0", as 0.20.4.
pub fn decode_geohash(g: &str) -> (f64, f64) {
    let (mut lat_a, mut lat_b) = (-90.0_f64, 90.0_f64);
    let (mut lon_a, mut lon_b) = (-180.0_f64, 180.0_f64);
    let mut even = true;
    for ch in g.to_lowercase().bytes() {
        let v = BASE32.iter().position(|&b| b == ch).unwrap_or(0);
        for b in (0..5).rev() {
            let bit = (v >> b) & 1;
            if even {
                let m = (lon_a + lon_b) / 2.0;
                if bit == 1 {
                    lon_a = m;
                } else {
                    lon_b = m;
                }
            } else {
                let m = (lat_a + lat_b) / 2.0;
                if bit == 1 {
                    lat_a = m;
                } else {
                    lat_b = m;
                }
            }
            even = !even;
        }
    }
    ((lat_a + lat_b) / 2.0, (lon_a + lon_b) / 2.0)
}

/// Mainland Australia, Tasmania and the near islands BOM forecasts for (a box, generous at the edges).
pub fn in_australia(lat: f64, lon: f64) -> bool {
    (-44.5..=-9.0).contains(&lat) && (112.0..=154.5).contains(&lon)
}

/// A real spot: on the earth, and not 0, 0.
pub fn valid(lat: f64, lon: f64) -> bool {
    lat.abs() <= 90.0 && lon.abs() <= 180.0 && !(lat == 0.0 && lon == 0.0)
}

/// "19.26° S, 146.82° E" (the name of a place with none).
pub fn describe(lat: f64, lon: f64) -> String {
    format!(
        "{}° {}, {}° {}",
        fixed(lat.abs(), 2),
        if lat < 0.0 { "S" } else { "N" },
        fixed(lon.abs(), 2),
        if lon < 0.0 { "W" } else { "E" }
    )
}

/// Distance in km (good enough for "nearest" and "moved far enough to look again").
pub fn km(lat1: f64, lon1: f64, lat2: f64, lon2: f64) -> f64 {
    let r = 6371.0;
    let d_lat = (lat2 - lat1).to_radians();
    let d_lon = (lon2 - lon1).to_radians();
    let a = (d_lat / 2.0).sin().powi(2)
        + lat1.to_radians().cos() * lat2.to_radians().cos() * (d_lon / 2.0).sin().powi(2);
    2.0 * r * a.sqrt().atan2((1.0 - a).sqrt())
}

const POINTS: [&str; 16] = [
    "N", "NNE", "NE", "ENE", "E", "ESE", "SE", "SSE", "S", "SSW", "SW", "WSW", "W", "WNW", "NW",
    "NNW",
];

/// 112° → "ESE".
pub fn compass(degrees: f64) -> &'static str {
    let d = (degrees % 360.0 + 360.0) % 360.0;
    let i = ((d / 22.5 + 0.5) as usize) % 16;
    POINTS.get(i).copied().unwrap_or("N")
}

/// "ESE" → 112.5.
pub fn degrees(point: &str) -> Option<f64> {
    let p = point.trim().to_uppercase();
    POINTS.iter().position(|x| *x == p).map(|i| i as f64 * 22.5)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn geohash_matches_the_reference() {
        assert_eq!(geohash(57.64911, 10.40744, 11), "u4pruydqqvj");
        assert_eq!(geohash(-19.26, 146.82, 6), "rk86kv");
        let (lat, lon) = decode_geohash("rk86kv");
        assert!((lat + 19.26).abs() < 0.01 && (lon - 146.82).abs() < 0.01);
    }

    #[test]
    fn australia_and_valid() {
        assert!(in_australia(-19.26, 146.82));
        assert!(in_australia(-42.88, 147.33));
        assert!(!in_australia(51.5, -0.12));
        assert!(!in_australia(-36.85, 174.76));
        assert!(valid(-19.26, 146.82));
        assert!(!valid(0.0, 0.0));
        assert!(!valid(91.0, 1.0));
        assert!(!valid(f64::NAN, 1.0));
        assert_eq!(describe(-19.2623, 146.8249), "19.26° S, 146.82° E");
        assert_eq!(describe(51.5, -0.125), "51.50° N, 0.13° W");
    }

    #[test]
    fn compass_points() {
        assert_eq!(compass(0.0), "N");
        assert_eq!(compass(112.0), "ESE");
        assert_eq!(compass(359.0), "N");
        assert_eq!(compass(-90.0), "W");
        assert_eq!(degrees("ESE"), Some(112.5));
        assert_eq!(degrees(" wnw "), Some(292.5));
        assert_eq!(degrees("nonsense"), None);
        assert!((km(-19.26, 146.82, -19.26, 146.915) - 10.0).abs() < 1.5);
    }
}
