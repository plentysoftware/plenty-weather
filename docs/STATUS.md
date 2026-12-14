# Plenty Weather: status

## Version

Released: 0.20.4 (beta), Kotlin on plenty-apps 3c7eaa8. Next: **0.21.0 (beta), rewritten in Rust** on branch `rust` (handover `docs/handovers/20261214 Plenty Weather design handover 1.1.0.md`); VERSION_CODE 7 (APKs 71, 72, 73).

## The Rust rewrite (branch `rust`)

- **Engine** (`crates/weather`, 14 Dec): 106 tests. **App logic** (`crates/logic`, 15 Dec): the Phone trait (Plenty Core's network as its default), what's kept and the takeover of 0.20.4 (the Open-Meteo key sealed), fetching side by side, places, the radar over BOM's FTP, every tab's view, the background check and its notifications, widgets, the today door, Plenty Connect, Your data and Backups, the folder sync, the connection check, Weather's pages. **App** (`crates/app`, Slint on plenty-ui) and `android/` (one APK per processor). Plenty Core: submodule on `weather-core2` (8226454, `http::fetch_step`). Not yet on the phone. Tick list: `docs/REWRITE.md`.
- **Left:** everything on the Pixel 9a (`docs/REWRITE.md` has the list); Sync with another device over the Wi-Fi (as To Do: the folder sync is offered, pairing isn't); the screens and household workflows (still the Kotlin's, main only).

## Decisions made for Declan

- 14 Dec (engine): **Kotlin's facts where the handover differs:** US AQI, the warning tag is the kind ("STORM"), 67 radars. **Three warning levels (people will notice):** severe = BOM's "major", cyclone or tsunami; watch = other warnings; information = what BOM doesn't call a warning. Settings from elsewhere are checked strictly; a place with an unknown zone uses UTC; the takeover keeps the sync marks; FTP has a 60-second limit; backups keep Plenty Core's 7 a day / 4 a week; quiet hours are Android's Do Not Disturb; BOM test vectors are made by hand to BOM's shapes (BOM refused this computer).
- 15 Dec (app): `places.json` stays where 0.20.4 kept it; everything else is in `weather-app.json`; 0.20.4's settings files are read once and left in place; the Open-Meteo key goes into the Keystore (`secret::keep`, `om_key`) and is never written to a file. 0.20.4's kept answers (`files/weather/`) are read if they're there, so the update opens with the last weather.
- 15 Dec (app): **no pull-to-refresh gesture of Slint's own:** a downward swipe at the top of Today, Hourly, Week or Alerts fetches again (Slint's `SwipeGestureHandler`); sideways swipes change place unless No swiping is on or the radar is zoomed in. Needs checking on the phone.
- 15 Dec (app): **a point outside Australia is named by its coordinates** ("51.50° N, 0.12° W", or the map link's own name): the shell has no geocoder (0.20.4 used Android's). For the Plenty Core chat. People adding a place abroad will notice.
- 15 Dec (app): BOM search results get their point from `/locations/<geohash>` (as 0.20.4), else the geohash's centre.
- 15 Dec (app): **Going online** lists the Bureau (a switch: off sets Forecast and Current conditions to Open-Meteo and the radar and warnings off), Open-Meteo ("Always on": the weather can't be shown without it) and OpenStreetMap (a switch: off hides Pick on a map).
- 15 Dec (app): **Import from Plenty Maps** shows 0.20.4's three steps with **Get Plenty Maps** (opens its page); there's no "Open Plenty Maps" button (the shell can't open another app by its package). **Add the Quick Settings tile** shows how to add it (Android 13's "add tile" request isn't in the shell). For the Plenty Core chat.
- 15 Dec (app): Choose what to export has two ticks, Your places and Settings (no "Plenty Connect details": that's Transfer between devices). Places alone is Weather's own file, both is Export everything (`.plenty`).
- 15 Dec (app): a short map link is read one address at a time with Plenty Core's new `http::fetch_step` (redirects handed back, https only, never to your own network), as 0.20.4's `MapLinks.lookUp`.
- 15 Dec (app): background jobs keep 0.20.4's WorkManager names (`plenty_weather_alerts`, `weather-widgets`) so the old schedules are replaced, not doubled. New widgets get Follow Widget style; 0.20.4's keep their background.

## Held (waiting for Declan's go)

- Nothing.

## For the Plenty Core chat

- A geocoder in the shell (naming a point abroad); opening another app by package (Open Plenty Maps); Android 13's request to add a Quick Settings tile; a pull-to-refresh piece; the Wi-Fi pairing (as To Do). `weather-core2` (8226454): `http::fetch_step` and `http::resolve`, with tests, not merged.

## For the Plenty Connect chat

- Handover §12 1–8 as written. The website listing: "rain in the next hour".
