# Plenty Weather: status

## Version

Released: 0.20.4 (beta), Kotlin on plenty-apps 3c7eaa8. Next: 0.21.0, rewritten in Rust (branch `rust`, handover `docs/handovers/20261214 Plenty Weather design handover 1.1.0.md`).

## The Rust rewrite (0.21.0, branch `rust`)

- Engine built (`crates/weather`, 14 Dec): places, settings, units, BOM and Open-Meteo requests and readers, the sources put together, warnings, screen words and tiles, radar maths, BOM's FTP without sockets, notifications, the today door, Weather's file both ways (byte for byte with 0.20.4), sync records, the takeover, the connection check, words. 106 tests. Tick list: `docs/REWRITE.md`.
- Next: Plenty Core's gaps (handover §12), then the app (`crates/app`), Kotlin `app/` left as it is until then.

## Decisions made for Declan

- 14 Dec (engine): **Kotlin's facts where the handover differs:** air quality is the US AQI (handover: European), the warning tag is the kind ("STORM", not "SEVERE THUNDERSTORM"), the radar list has 67 radars (248 is its rows). Reason: a rewrite keeps what 0.20.4 does.
- 14 Dec: **three warning levels (people will notice):** severe = BOM's "major", any cyclone or tsunami (0.20.4's red); watch = any other warning (0.20.4's amber); information = what BOM doesn't call a warning (Flood Watch, advice), also amber before. Reason: the Standard's card has three levels and 0.20.4 had two.
- 14 Dec: settings from elsewhere: `n_every` brought into 15–1440 (as 0.20.4 read it); `n_daily` only −1 to 1439 and `widget_every` only 0 to 1440, others refused (0.20.4 stored any whole number). Reason: the handover's "unknown values are refused".
- 14 Dec: a place with an unknown time zone uses UTC (0.20.4: the phone's). A place from another phone with no id gets `p-<geohash>` (0.20.4: a random id) so both phones agree. Reason: the engine has no phone and no random source.
- 14 Dec: the takeover keeps the sync marks as they are (handover: "as already sent"): nothing sent is resent, and a change 0.20.4 hadn't sent yet still goes. `om_key` comes out of the settings for Plenty Core's sealed storage.
- 14 Dec: BOM's FTP gets a 60-second limit on a whole radar load as well as 0.20.4's 8 s connect and 15 s read limits. Reason: "a hard time limit on everything".
- 14 Dec: how many backups are kept is Plenty Core's (7 a day, 4 a week, or the person's choice); the handover's "newest 8" isn't the engine's.
- 14 Dec: quiet hours are Android's Do Not Disturb (0.20.4 had none of its own); only emergencies may sound through it. The Alerts summary uses the handover's words, without the time.
- 14 Dec: 0.20.4's words written straight in Kotlin (conditions, tiles, credits, notifications, connection check) are copied exactly into `words/new.json`; map links read by our own code (no regex crate); the only crates are `jiff` and `serde_json`.
- 14 Dec: BOM refused this computer (403), so the BOM test vectors are made by hand to BOM's shapes; Open-Meteo and BOM FTP vectors are real (`crates/weather/tests/vectors/README.md`). Replace the BOM ones from a phone in Australia.

## Held (waiting for Declan's go)

- Nothing.

## Click-test first

- Nothing new to click yet (engine only).

## For the Plenty Core chat

- Handover §12 1–11 as written, plus: run BOM's FTP for the engine's `ftp` (sockets, passive data connection to the same host, the limits); the network piece's https-only, 4 MB cap, 6 s connect, 15 s total and IPv6/IPv4 racing; the shell's `geo:`/shared text, rough location and the today door (`today::AUTHORITY`, `COLUMNS`); the sealed `om_key`; the takeover's prefs maps.

## For the Plenty Connect chat

- Handover §12 1–8 as written. The website listing: "rain in the next hour".
