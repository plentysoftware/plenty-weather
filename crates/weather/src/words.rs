//! Weather's words: `words/en.json` (exactly 0.20.4's strings, by their `w_*` keys) and `words/new.json` (words the
//! rewrite adds, never replacing one of 0.20.4's). Every word the engine gives a person comes from here.

use std::collections::HashMap;
use std::sync::OnceLock;

fn read(text: &str) -> HashMap<String, String> {
    let v: serde_json::Value = serde_json::from_str(text).unwrap_or_default();
    v.get("words")
        .and_then(|w| w.as_object())
        .map(|o| {
            o.iter()
                .filter_map(|(k, v)| v.as_str().map(|s| (k.clone(), s.to_string())))
                .collect()
        })
        .unwrap_or_default()
}

fn table() -> &'static HashMap<String, String> {
    static T: OnceLock<HashMap<String, String>> = OnceLock::new();
    T.get_or_init(|| {
        let mut t = read(include_str!("../words/en.json"));
        for (k, v) in read(include_str!("../words/new.json")) {
            t.entry(k).or_insert(v);
        }
        t
    })
}

/// Whether there's a word for `key`.
pub fn has(key: &str) -> bool {
    table().contains_key(key)
}

/// A word by its key. A key with no word gives the key itself (a mistake a test catches, never a crash).
pub fn w(key: &str) -> String {
    table().get(key).cloned().unwrap_or_else(|| key.to_string())
}

/// A word with its blanks filled, in order: `%1$s`, `%2$d`... by number, then plain `%s` and `%d` in turn.
pub fn fill(key: &str, args: &[&str]) -> String {
    fill_text(&w(key), args)
}

/// [`fill`] for text already looked up.
pub fn fill_text(text: &str, args: &[&str]) -> String {
    let mut s = text.to_string();
    for (i, a) in args.iter().enumerate() {
        s = s
            .replace(&format!("%{}$s", i + 1), a)
            .replace(&format!("%{}$d", i + 1), a);
    }
    let mut out = String::with_capacity(s.len());
    let mut rest = s.as_str();
    let mut next = args.iter();
    while let Some(p) = rest.find('%') {
        let (before, after) = rest.split_at(p);
        out.push_str(before);
        if after.starts_with("%s") || after.starts_with("%d") {
            match next.next() {
                Some(a) => out.push_str(a),
                None => out.push_str(after.get(..2).unwrap_or_default()),
            }
            rest = after.get(2..).unwrap_or_default();
        } else {
            out.push('%');
            rest = after.get(1..).unwrap_or_default();
        }
    }
    out.push_str(rest);
    out
}

/// A counted word: `key#one` for 1, else `key#other`, with the count filled in.
pub fn count(key: &str, n: i64) -> String {
    let k = if n == 1 {
        format!("{key}#one")
    } else {
        format!("{key}#other")
    };
    fill(&k, &[&n.to_string()])
}

/// "a, b and c" (one item is itself; none is "").
pub fn list(parts: &[String]) -> String {
    match parts.split_last() {
        Some((last, rest)) if !rest.is_empty() => {
            format!("{} {} {last}", rest.join(", "), w("w_and"))
        }
        Some((last, _)) => last.clone(),
        None => String::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn words_from_0_20_4() {
        assert_eq!(w("w_today"), "Today");
        assert_eq!(w("w_import_not_weather"), "That isn't a Weather file");
        assert_eq!(fill("w_added", &["Cairns"]), "Added Cairns");
        assert_eq!(
            fill("w_loading_progress", &["2", "5"]),
            "2 of 5 weather services answered"
        );
        assert_eq!(count("w_imported", 1), "Added 1 place");
        assert_eq!(count("w_imported", 3), "Added 3 places");
        assert_eq!(
            fill("w_step_of", &["1", "2", "Finding where you are…"]),
            "Step 1 of 2: Finding where you are…"
        );
    }

    #[test]
    fn new_words_never_replace_old_ones() {
        let old = read(include_str!("../words/en.json"));
        let new = read(include_str!("../words/new.json"));
        assert!(old.len() >= 238);
        for k in new.keys() {
            assert!(!old.contains_key(k), "{k} is already one of 0.20.4's words");
        }
    }

    #[test]
    fn every_word_the_engine_asks_for_is_there() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let mut missing = Vec::new();
        for entry in std::fs::read_dir(dir).unwrap() {
            let text = std::fs::read_to_string(entry.unwrap().path()).unwrap();
            for (i, _) in text.match_indices("\"w_") {
                let key: String = text[i + 1..]
                    .chars()
                    .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
                    .collect();
                // a key made with format! ("w_tile_{id}") ends with "_"
                if !key.ends_with('_') && !has(&key) && !has(&format!("{key}#other")) {
                    missing.push(key);
                }
            }
        }
        assert!(missing.is_empty(), "no words for {missing:?}");
    }

    #[test]
    fn filling() {
        assert_eq!(fill_text("%s and %d", &["a", "2"]), "a and 2");
        assert_eq!(fill("w_tile_rain_chance", &["60"]), "60% chance today");
        assert_eq!(fill_text("%s %s", &["one"]), "one %s");
        assert_eq!(w("no_such_word"), "no_such_word");
        assert_eq!(list(&["a".into(), "b".into(), "c".into()]), "a, b and c");
        assert_eq!(list(&["a".into()]), "a");
        assert_eq!(list(&[]), "");
    }
}
