#!/usr/bin/env python3
"""Makes crates/weather/words/en.json from 0.20.4's app/src/main/res/values/strings.xml: every string by its key,
exactly as Android shows it (its escapes undone), plurals as name#one / name#other. Run from the repo root:

    python3 tools/words.py

0.20.4's app/ left the rust branch at 0.22.0: to run this again, take app/src/main/res/values/strings.xml from the
v0.20.4 tag first (git checkout v0.20.4 -- app/src/main/res/values/strings.xml).
"""
import json
import re
import xml.etree.ElementTree as ET

SRC = "app/src/main/res/values/strings.xml"
OUT = "crates/weather/words/en.json"


def android_text(el):
    raw = "".join(el.itertext())
    # Android: surrounding quotes keep spaces; \' \" \\ \n \t \@ \? are escapes
    raw = raw.strip()
    if len(raw) >= 2 and raw[0] == '"' and raw[-1] == '"':
        raw = raw[1:-1]
    out = []
    i = 0
    while i < len(raw):
        c = raw[i]
        if c == "\\" and i + 1 < len(raw):
            n = raw[i + 1]
            out.append({"n": "\n", "t": "\t"}.get(n, n))
            i += 2
            continue
        out.append(c)
        i += 1
    return re.sub(r"[ \n\t]+", " ", "".join(out)) if "\\n" not in raw else "".join(out)


def main():
    words = {}
    root = ET.parse(SRC).getroot()
    for el in root:
        name = el.get("name")
        if el.tag == "string":
            words[name] = android_text(el)
        elif el.tag == "plurals":
            for item in el.findall("item"):
                words[name + "#" + item.get("quantity")] = android_text(item)
    out = {
        "about": "Plenty Weather's own words, exactly as 0.20.4's res/values/strings.xml (made by tools/words.py). "
        "Plurals as name#one / name#other.",
        "words": dict(sorted(words.items())),
    }
    with open(OUT, "w", encoding="utf-8") as f:
        json.dump(out, f, ensure_ascii=False, indent=2)
        f.write("\n")
    print(len(words), "words")


if __name__ == "__main__":
    main()
