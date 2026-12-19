# Plenty Weather: status

## 0.22.0 released (19 Dec 2026)

- **Released:** https://github.com/plentysoftware/plenty-weather/releases/tag/v0.22.0 (pre-release, beta), from `main` ef21c89, Release run 50455093948, on Plenty Core 0.33.0 (b75dbcd).
- **Signing:** all three APKs (arm64, armv7, x86_64) checked with `apksigner verify --print-certs`: SHA-256 `1a5e1a45d5a311f2806e65d273ced968aea737f7d70c9c5c8eb4bfe62a45d83b`, the family key.
- **F-Droid:** plenty-fdroid repo.yml 50456121549 green; https://apps.plentysoftware.org/repo/index-v1.json lists 0.22.0.
- **Website:** plentysoftware.org deploy.yml 50459062932 green; plentysoftware.org/apps/weather/ shows 0.22.0.
- **Old releases:** 0.20.4 deleted; 0.21.0 kept as the fallback. Tags kept.

## Version

Released: **0.22.0 (beta)** (19 Dec 2026, `v0.22.0 at ef21c89`), on Plenty Core 0.33.0 (above). Before it: **0.21.0 (beta), rewritten in Rust** (15 Dec 2026, `v0.21.0 at d0b0cc7`), VERSION_CODE 7 (APKs 71, 72, 73), on Plenty Core 0.14.0 (7f493a9, Weather's pieces). Before it: 0.20.4 (beta), Kotlin on plenty-apps 3c7eaa8.

## The Rust rewrite (branch `rust`)

- **Built:** engine (`crates/weather`, 109 tests), app logic (`crates/logic`), app (`crates/app`, Slint on plenty-ui), `android/`. Tick list and phone notes: `docs/REWRITE.md`.
- **On the Pixel 9a (15 Dec, `.debug` from GitHub):** first open, places (search, My location, coordinates, `geo:` links, remove and bring back), Today, Hourly, Week, Radar, Alerts, swiping and pulling down, Settings and its pages, Going online, the connection check, shortcuts, the four channels. Fixed there: the Radar tab froze the app (a lock taken twice), and nine smaller things (REWRITE).
- **Not checked on the phone:** the takeover over a real 0.20.4 (its debug build won't install beside Declan's Plenty apps: their shared permission), widgets and the tile (Declan's home screen), Do Not Disturb access, the background check's notifications (WorkManager won't run a periodic job early), the today door (debug builds can't hold SHARE_TODAY), files (Export, Backups: Android's file picker), Plenty Connect.
- **Since 0.21.0 (on `rust`, not released): Sync with another device over the Wi-Fi** (Settings › Plenty Connect › Other ways to sync), Plenty Core's runner wired as Recipes and Little Joey: pairing by QR code with the six-digit check, the paired devices, pairings from the other Plenty apps here, Sync now, Unpair, a background sync at the next whole interval. It carries Weather's two records (your places, the settings that travel) with What this app sends honoured, and waits while the phone is joined to Plenty Connect. Built on Weather's Core pin (0.14.0): nothing new was needed from Core. Weather moves to the newest Core at its next update. Built green on GitHub (880cc1c, Build 49858342640); not checked on phones yet (part B: two phones on one Wi-Fi). The README's "Pairing two phones over your Wi-Fi is coming back in a later version" changes when it's released.
- **BOM didn't answer the phone tonight** (no answer in 15 s; this computer gets 403 or nothing): Weather fell back to Open-Meteo and said so. Released anyway (15 Dec): Weather asks BOM exactly as 0.20.4 did (same addresses, same User-Agent), so the 403 is this network's, not the new code's. Still to check on another network.

## Decisions made for Declan

- 14 Dec (engine): **Kotlin's facts where the handover differs:** US AQI, the warning tag is the kind ("STORM"), 67 radars. **Three warning levels (people will notice):** severe = BOM's "major", cyclone or tsunami; watch = other warnings; information = what BOM doesn't call a warning. Quiet hours are Android's Do Not Disturb; FTP has a 60-second limit; BOM test vectors are made by hand to BOM's shapes.
- 15 Dec (app): `places.json` stays where 0.20.4 kept it; the rest is in `weather-app.json`; 0.20.4's settings are read once and left in place; the Open-Meteo key goes into the Keystore (`om_key`); 0.20.4's kept weather is read so the update opens with it.
- 15 Dec (app): **pull to refresh is a downward swipe at the top** (Slint has no pull-to-refresh); sideways swipes change place unless No swiping is on or the radar is zoomed in. Works on the phone.
- 15 Dec: **a point outside Australia is named by OpenStreetMap's Nominatim** (reverse look-up, `zoom=10`, English: the town or city, then the state and country, as 0.20.4's Android geocoder did), only while Going online › OpenStreetMap is on; at most one request a second, a User-Agent naming Plenty Weather and its GitHub page, answers kept for the run and the name kept with the place; else its coordinates. It's also asked when BOM doesn't answer for a point in Australia. People will notice: London is "Greater London", Queenstown "Queenstown-Lakes District".
- 15 Dec (app): **Going online** lists the Bureau (off: Open-Meteo gives the forecast, radar and warnings off), Open-Meteo ("Always on") and OpenStreetMap (off: no Pick on a map, points abroad named by coordinates), each with what it's for under it.
- 15 Dec (app): **Import from Plenty Maps** shows the three steps and Get Plenty Maps (no Open Plenty Maps); **Add the Quick Settings tile** shows how. Choose what to export has Your places and Settings. Short map links are read one address at a time (`http::fetch_step`). Background jobs keep 0.20.4's WorkManager names; new widgets get Follow Widget style.
- 15 Dec: **released without seeing BOM answer** (see above); Plenty Core `weather-core3` merged as 0.14.0, as every app's Core branch has been.
- 15 Dec: first open shows the Today sun on the app's tile (FirstOpen colours its picture white; the full-colour logo became a white square).

- 17 Dec (Wi-Fi pairing): **0.20.4's pairings carry over** (its `<no-backup>/plenty_sync` and `plenty_connect_othersync` status, as Recipes), so phones paired on 0.20.4 keep syncing without pairing again. **Sync through a folder stays Weather's own round** (released in 0.21.0, its own ledger); the runner does the device only. **While joined to Plenty Connect the device sync doesn't run at all** (not only sends nothing): Plenty Connect keeps the same two records in step, so nothing goes twice; the device page and Other ways to sync say so, and Sync now says so too. **Unpair asks first** (and offers "in every Plenty app" when other apps use the pairing), as Recipes. The background sync is its own one-off job (`weather_other_sync`) at the next whole interval of Weather's sync interval (at least 15 minutes), started when Weather opens and after each sync.
- 17 Dec: the Wi-Fi permissions (`ACCESS_NETWORK_STATE`, `ACCESS_WIFI_STATE`, `CHANGE_WIFI_MULTICAST_STATE`) are back in the manifest; 0.20.4 had them through the family's sync library.
- 17 Dec: the old Kotlin app/ stays on rust for now (Declan said to remove it; not yet): tour.yml (tools/tour.py) finds 0.20.4's Kotlin screens by their Android activities (Main, WeatherSettings, WidgetSetup), and the screens seed (tools/screens_seed.sh) writes 0.20.4's places.json and saved BOM answer. The Rust app is one Android screen with none of these, so the check can't go through the same screens until it's rewritten for the Rust app; app/ goes then (and its model files with it), with the workflow moved to android/ as Budget's, Recipes' and To Do's were. Screens now checks the Rust app with Plenty Core's screens check on the six screens (it built the Kotlin app), as Calendar and Camera do, with the same test data written before the first start (the Rust app takes 0.20.4's places.json over); before the first start, tools/screens-before.sh has the made-up person allow screenshots (shared_prefs/Prefs.xml, taken over at the first start); until that's answered the app hides itself, so every picture was black (Price Tracker's find, 17 Dec); a broken step fails the check.
- 17 Dec, Declan ("all yes"): **every app's backup carries the bin.** Weather's file (backups, and Your data's export) has the bin's removed places as an extra `bin` list that 0.20.4 and older builds leave out (with an empty bin the file is still 0.20.4's byte for byte); bringing one in puts each back in the bin with its time, skips one already in the bin, one within 2 km of a place here and one that has waited 30 days, and a place in this phone's bin is no longer added back as a place from an older backup (`data::tests::the_bin_goes_in_the_backup_and_comes_back_to_the_bin`). Also: Screens pictures keep showing the app already set up for first open; the privacy round's design calls are accepted as in Plenty Core's STATUS.

## 0.22.0 (the alignment round, 18 Dec): on branch `rust`, not released

- **0.22.0 green (19 Dec):** release sha ef21c89 on Plenty Core v0.33.0 (b75dbcd), VERSION_CODE 8: Build 50446622476, Screens 50446622472 (all six), Household 50452776103 (debug and release). Sent to the coordinator to release (Declan: the coordinator releases every green app).

- **0.22.0 ready:** (runs below).
- **Plenty Core v0.33.0 (19 Dec, b570cf7, f731427):** the submodule at v0.33.0 (b75dbcd). Join Plenty Connect through Core's one flow (`join_glue!`, `ShellJoin`, `open_join` from first open and `Tapped::Join`; Weather's own Use Plenty Connect? screen, paste dialog and join scanning deleted, Transfer's scan kept); Help (`HelpScreen`, three questions of Weather's) and Send feedback (`FeedbackScreen`); the privacy round through `plenty_shell::privacy_round` (rough location kept for My location); Add the Quick Settings tile asks Android for the Radar tile; Import from Plenty Maps opens Plenty Maps (`apps::open`); the Radar's problem card has Try again and Connection check; a place shared before first open is added after Start fresh; debug builds signed with the family's debug key in the repo. Two columns: Weather has no list and detail (its tabs are one place's weather), so ListDetail doesn't apply. Screens' findings of 18 Dec fixed: a place added from Settings › Places' map comes back to Places (Back from the main screen closed the app), and Emergencies through Do Not Disturb says why before Android's page. Noted, not worked round: in the normal and dark walks a Flood Watch notice from the made-up warnings dropped down over Join Plenty Connect's page as it was read (picture 002), so the check didn't see Scan and Paste; the other four saw them.
- **Plenty Core 0.32.0's list:** `Tapped::Move` and `Tapped::Open`; `sync_restoring`: Weather keeps its own round, which already ran `client.restore` first; `tools/slint.sh`; `GPL-3.0-only`; `settings::App.export` (a password, no Plenty Connect details). From older Cores: `PlentyActivity` with the new intent handled while open (a notice's button, the widget, a shortcut, the Radar tile, a shared place) and `SettingsEntry` through `PlentyOpen` (Android's app-settings button only opened the app); the privacy round: rough location (My location rounded to about a suburb before any service sees it), offline mode, a proxy, What this app sent, Is this app genuine?
- **Phone click-through fixed:** the loading bar keeps moving until every service answers (it sat still on "2 of 6"); ". Updating…" is spoken with the place's name; the empty screen has Use my location as well as Add a place; Today's next 24 hours names the place's own time when it isn't the phone's ("Hobart time"). Left: the first weather takes as long as the slowest of six services (Weather waits for all of them; showing what has come first needs Weather's fetch reworked, for round 2); search results for "Hobart" list American Hobarts after the Tasmanian one (Open-Meteo's order, Australia's first); Add a place's five ways are buttons as the handover draws them; Join's camera-only route waits for Core 0.33.0.
- **Alignment findings (part 1 §0 and §4) fixed:** Other ways to sync's two rows (and every lined row), Help, Plenty Software, wrapped rows, the gesture bar, Privacy last in About (Core 0.32.0); Alerts no longer gives a false all-clear when the Bureau can't be reached (Held: the suggestion built, `wa_warnings_unreached`); 0.20.4's Kotlin `app/` and the root Gradle files left `rust`: Household, Tour and Screens (release build) build the Rust app through `android/`'s `:app:checkDebug` / `:app:checkRelease` (`tools/build-rust.sh`); Screens has a whole walk's time and runs in en-AU (Core 0.32.0's check), so its pictures show Celsius.

## Feature parity (0.22.0)

Against 0.20.4 (Kotlin, `main` before the rewrite), the design handover and REWRITE.md.

- [x] Places: search (BOM and Open-Meteo), My location (now checked again each time the app comes back, as 0.20.4), Pick on a map, coordinates or a map link, a `geo:` link or map text shared in (now also while the app is open), Share (QR and other ways), move up and down, remove to the bin
- [x] Today, Hourly (chips and the 48-hour chart), Week (14 days), Radar (pick, ranges, play), Alerts (Read the full warning, Notify me about)
- [x] Notifications: warnings, rain soon, the daily forecast, their buttons (now also while the app is open), Emergencies through Do Not Disturb
- [x] Widgets with setup, Update now; three shortcuts; the Radar tile
- [x] Settings: sources, units, Today's tiles, Notifications, Permissions, Make it yours, Privacy and security (with the privacy round), the connection check with Copy results, Your data, Backups, Recycle bin, Help, About
- [x] Today door for Plenty Clock; Plenty Connect; sync through a folder; sync with another device (new)
- [x] The empty screen's two ways: Use my location and Add a place (back in 0.22.0)
- [x] The Radar tab's problem card: Try again and Connection check (0.20.4's RadarPanel)
- [x] Open Plenty Maps from Import from Plenty Maps (Core 0.33.0's `apps::open`)
- [x] A place shared to Weather before first open: added after Start fresh
- [x] Add the Quick Settings tile asks Android (Core 0.33.0)
- [x] Join Plenty Connect, Help and Send feedback (Core 0.33.0)
- [ ] Choose what to export › Your Plenty Connect details: needs Declan. Handover §7.4 lists it, 0.20.4 never had it, and Weather's export is its own JSON; suggested: leave it out, as Plenty Connect's own Join does the job now

## Held (waiting for Declan's go)

- (18 Dec: built) Alerts said "No warnings right now" when BOM's warnings couldn't be fetched; it now says the Bureau couldn't be reached.

## For the Plenty Core chat

- `weather-core3` merged as Plenty Core 0.14.0 (7f493a9).
- Opening another app by package (Open Plenty Maps); Android 13's add-tile request; a pull-to-refresh piece. (The Wi-Fi pairing needed nothing new: built on 0.14.0's runner.)

## For the Plenty Connect chat

- Handover §12 1–8 as written. The website listing: "rain in the next hour".
