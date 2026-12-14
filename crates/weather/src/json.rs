//! JSON the way 0.20.4 read and wrote it with Android's `org.json`:
//! - reading: the `opt*` calls (a number written as text still counts, null or missing is nothing, nothing fails);
//! - writing: `JSONObject.toString()` and `toString(2)` exactly, "/" written as "\/", a whole double written
//!   without ".0", so files made here are byte for byte what 0.20.4 makes;
//! - numbers as text: Java's `String.format("%.4f")` (half up on the shortest decimal) and `Math.round`.

use serde_json::{Map, Number, Value};

/// A number: a JSON number, or text holding one (`optDoubleOrNull` in 0.20.4's `Bom.kt`). NaN is nothing.
pub fn opt_f64(o: &Map<String, Value>, key: &str) -> Option<f64> {
    value_f64(o.get(key)?)
}

/// [`opt_f64`] for a value on its own (an array's element).
pub fn value_f64(v: &Value) -> Option<f64> {
    let d = match v {
        Value::Number(n) => n.as_f64()?,
        Value::String(s) => s.trim().parse::<f64>().ok()?,
        _ => return None,
    };
    if d.is_nan() {
        None
    } else {
        Some(d)
    }
}

/// Text that isn't blank or the word "null" (`optStringOrNull`). Numbers and booleans count as their text.
pub fn opt_text(o: &Map<String, Value>, key: &str) -> Option<String> {
    let s = match o.get(key)? {
        Value::String(s) => s.clone(),
        Value::Number(n) => n.to_string(),
        Value::Bool(b) => b.to_string(),
        _ => return None,
    };
    if s.trim().is_empty() || s == "null" {
        None
    } else {
        Some(s)
    }
}

/// `optString`: the text, or "" when missing or null.
pub fn opt_string(o: &Map<String, Value>, key: &str) -> String {
    match o.get(key) {
        Some(Value::String(s)) => s.clone(),
        Some(Value::Number(n)) => n.to_string(),
        Some(Value::Bool(b)) => b.to_string(),
        _ => String::new(),
    }
}

/// `optBoolean(key, default)`: a boolean, or the text "true"/"false" in any case.
pub fn opt_bool(o: &Map<String, Value>, key: &str, default: bool) -> bool {
    match o.get(key) {
        Some(Value::Bool(b)) => *b,
        Some(Value::String(s)) if s.eq_ignore_ascii_case("true") => true,
        Some(Value::String(s)) if s.eq_ignore_ascii_case("false") => false,
        _ => default,
    }
}

/// `optLong(key)`: a whole number (a fraction cut short), or 0.
pub fn opt_i64(o: &Map<String, Value>, key: &str) -> i64 {
    o.get(key).and_then(value_i64).unwrap_or(0)
}

/// A whole number from a value (a fraction cut short, as Java's cast; NaN is 0 and the ends saturate).
pub fn value_i64(v: &Value) -> Option<i64> {
    match v {
        Value::Number(n) => n.as_i64().or_else(|| n.as_f64().map(|d| d as i64)),
        Value::String(s) => {
            let t = s.trim();
            t.parse::<i64>()
                .ok()
                .or_else(|| t.parse::<f64>().ok().map(|d| d as i64))
        }
        _ => None,
    }
}

/// The first `max` characters of `s` (`String.take`).
pub fn take(s: &str, max: usize) -> String {
    s.chars().take(max).collect()
}

/// A double as a JSON value, the way `JSONObject.put(key, double)` writes it back: a whole number as a whole
/// number. Not finite is null (org.json refuses those).
pub fn num(d: f64) -> Value {
    if !d.is_finite() {
        return Value::Null;
    }
    if d.fract() == 0.0 && d.abs() < 9.0e15 {
        return Value::from(d as i64);
    }
    Number::from_f64(d)
        .map(Value::Number)
        .unwrap_or(Value::Null)
}

/// Java's `Double.toString` for the numbers org.json writes (`numberToString`): whole numbers without ".0",
/// plain decimals from 0.001 to 10 000 000, and Java's "1.0E-4" form outside that.
pub fn java_number(d: f64) -> String {
    if !d.is_finite() {
        return "null".into();
    }
    if d.fract() == 0.0 && d.abs() < 9.2e18 {
        return format!("{}", d as i64);
    }
    let a = d.abs();
    if (1.0e-3..1.0e7).contains(&a) {
        return format!("{d}");
    }
    // scientific, as Java: one digit, a point, the rest (at least one), "E", the exponent
    let s = format!("{a:e}");
    let (mant, exp) = s.split_once('e').unwrap_or((s.as_str(), "0"));
    let mant = if mant.contains('.') {
        mant.to_string()
    } else {
        format!("{mant}.0")
    };
    format!("{}{mant}E{exp}", if d < 0.0 { "-" } else { "" })
}

fn write_string(out: &mut String, s: &str) {
    out.push('"');
    for c in s.chars() {
        match c {
            '"' | '\\' | '/' => {
                out.push('\\');
                out.push(c);
            }
            '\t' => out.push_str("\\t"),
            '\u{8}' => out.push_str("\\b"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\u{c}' => out.push_str("\\f"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
}

fn write_number(out: &mut String, n: &Number) {
    if let Some(i) = n.as_i64() {
        out.push_str(&i.to_string());
    } else if let Some(u) = n.as_u64() {
        out.push_str(&u.to_string());
    } else {
        out.push_str(&java_number(n.as_f64().unwrap_or(0.0)));
    }
}

fn write(out: &mut String, v: &Value, indent: usize, level: usize) {
    let nl = |out: &mut String, lvl: usize| {
        if indent > 0 {
            out.push('\n');
            out.push_str(&" ".repeat(indent * lvl));
        }
    };
    match v {
        Value::Null => out.push_str("null"),
        Value::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
        Value::Number(n) => write_number(out, n),
        Value::String(s) => write_string(out, s),
        Value::Array(a) => {
            out.push('[');
            for (i, e) in a.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                nl(out, level + 1);
                write(out, e, indent, level + 1);
            }
            if !a.is_empty() {
                nl(out, level);
            }
            out.push(']');
        }
        Value::Object(o) => {
            out.push('{');
            for (i, (k, e)) in o.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                nl(out, level + 1);
                write_string(out, k);
                out.push_str(if indent > 0 { ": " } else { ":" });
                write(out, e, indent, level + 1);
            }
            if !o.is_empty() {
                nl(out, level);
            }
            out.push('}');
        }
    }
}

/// `JSONObject.toString()`: no spaces.
pub fn to_android(v: &Value) -> String {
    let mut s = String::new();
    write(&mut s, v, 0, 0);
    s
}

/// `JSONObject.toString(2)`: two spaces, `"key": value`.
pub fn to_android_pretty(v: &Value) -> String {
    let mut s = String::new();
    write(&mut s, v, 2, 0);
    s
}

/// Java's `Math.round` (and Kotlin's `roundToInt`): half up, towards positive infinity.
pub fn round(d: f64) -> i64 {
    if d.is_nan() {
        return 0;
    }
    (d + 0.5).floor() as i64
}

/// Java's `String.format(Locale.US, "%.Nf", d)`: the shortest decimal for `d`, rounded half up to `places`.
pub fn fixed(d: f64, places: usize) -> String {
    if !d.is_finite() {
        return if d.is_nan() {
            "NaN".into()
        } else if d > 0.0 {
            "Infinity".into()
        } else {
            "-Infinity".into()
        };
    }
    let neg = d.is_sign_negative() && d != 0.0;
    let s = format!("{}", d.abs());
    let (int, frac) = s.split_once('.').unwrap_or((s.as_str(), ""));
    let mut digits: Vec<u8> = int.bytes().map(|b| b - b'0').collect();
    let int_len = digits.len();
    let mut f: Vec<u8> = frac.bytes().map(|b| b - b'0').collect();
    let round_up = f.get(places).is_some_and(|&x| x >= 5);
    f.resize(places, 0);
    digits.extend(f);
    if round_up {
        let mut i = digits.len();
        loop {
            if i == 0 {
                digits.insert(0, 1);
                break;
            }
            i -= 1;
            if let Some(x) = digits.get_mut(i) {
                if *x == 9 {
                    *x = 0;
                } else {
                    *x += 1;
                    break;
                }
            }
        }
    }
    let int_len = int_len + (digits.len() - int_len - places);
    let text: String = digits.iter().map(|d| char::from(b'0' + d)).collect();
    let (a, b) = text.split_at(int_len.min(text.len()));
    let body = if places == 0 {
        a.to_string()
    } else {
        format!("{a}.{b}")
    };
    let zero = body.chars().all(|c| c == '0' || c == '.');
    if neg && !zero {
        format!("-{body}")
    } else {
        body
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn reads_like_org_json() {
        let v = json!({"a": 5, "b": "7.5", "c": null, "d": "null", "e": " ", "f": true, "g": "TRUE", "h": 2.9});
        let o = v.as_object().cloned().unwrap_or_default();
        assert_eq!(opt_f64(&o, "a"), Some(5.0));
        assert_eq!(opt_f64(&o, "b"), Some(7.5));
        assert_eq!(opt_f64(&o, "c"), None);
        assert_eq!(opt_text(&o, "d"), None);
        assert_eq!(opt_text(&o, "e"), None);
        assert_eq!(opt_text(&o, "a").as_deref(), Some("5"));
        assert_eq!(opt_string(&o, "c"), "");
        assert!(opt_bool(&o, "f", false));
        assert!(opt_bool(&o, "g", false));
        assert!(opt_bool(&o, "zz", true));
        assert_eq!(opt_i64(&o, "h"), 2);
        assert_eq!(opt_i64(&o, "zz"), 0);
        assert_eq!(take("héllo", 2), "hé");
    }

    #[test]
    fn writes_like_android() {
        let v = json!({"tz": "Australia/Brisbane", "lat": -19.26, "lon": num(146.0), "e": {}, "a": [], "n": null,
            "q": "say \"hi\"\n\u{1}"});
        assert_eq!(
            to_android(&v),
            r#"{"tz":"Australia\/Brisbane","lat":-19.26,"lon":146,"e":{},"a":[],"n":null,"q":"say \"hi\"\n\u0001"}"#
        );
        let p = json!({"app": "weather", "places": [{"id": "x"}], "settings": {}});
        assert_eq!(
            to_android_pretty(&p),
            "{\n  \"app\": \"weather\",\n  \"places\": [\n    {\n      \"id\": \"x\"\n    }\n  ],\n  \"settings\": {}\n}"
        );
        assert_eq!(java_number(0.0001), "1.0E-4");
        assert_eq!(java_number(12345678.5), "1.23456785E7");
        assert_eq!(java_number(-19.26), "-19.26");
        assert_eq!(num(f64::NAN), Value::Null);
    }

    #[test]
    fn numbers_as_java_writes_them() {
        assert_eq!(fixed(-19.2623456, 4), "-19.2623");
        assert_eq!(fixed(146.79, 4), "146.7900");
        assert_eq!(fixed(0.125, 2), "0.13");
        assert_eq!(fixed(146.82005, 4), "146.8201");
        assert_eq!(fixed(9.99, 1), "10.0");
        assert_eq!(fixed(-0.00001, 2), "0.00");
        assert_eq!(fixed(99.5, 0), "100");
        assert_eq!(fixed(1e21, 1), "1000000000000000000000.0");
        assert_eq!(round(2.5), 3);
        assert_eq!(round(-2.5), -2);
        assert_eq!(round(31.4), 31);
        assert_eq!(round(f64::NAN), 0);
    }
}
