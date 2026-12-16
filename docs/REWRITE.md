# Plenty Weather in Rust: the definition of done

Copied from `20261214 Plenty Weather design handover 1.1.0.md` §10. Tick each one off against the new app. A line is
ticked only when the whole of it works in the new app; what the engine (`crates/weather`) already does for a line is
noted under it as "Engine:". The app (screens, the shell, Plenty Core's pieces) isn't built yet.

## Screens

- the main screen: the top bar, big and small
  - Engine: [x] "33" · "Partly cloudy · feels like 38°" · "High 34° · Low 24° · Updated 8 min ago" ("Updating…") · the small bar · "My location · 1 of 3" / "2 of 3" / the area (`screen::top_bar`, `place::position_line`)
- Today, with warnings, loading and nothing-came states
  - Engine: [x] warning cards, at most 3 (`warnings::card`) · "Today: …" and "Fire danger: …" · the next hour (title, 5 bars, labels) · 24 hours ("Now", chance from 5%) · 7 days with the week's range · the 12 tiles, those with nothing left out (`screen::tiles`) · the problems line · "2 of 5 weather services answered" · retry after 20 s (`forecast::RETRY_MS`) · the credits
- Hourly (48 hours) · Week (14 days, a day open) · Radar (with Which radar?, loading, off and outside Australia) · Alerts (with none and off)
  - Engine: [x] 48 hours from an hour ago (`forecast::combine`) · the muted line ("0.4 mm · 26 km/h NE · UV 9 · 62%") · 14 days, BOM's 7 then the models' · the day's source and the model's name · Which radar? rows, "Townsville · 128 km", the loading count, the radar's words · Alerts' count line, "Issued … · until …", the phase, the full text or its problem
- No places yet · First open (and "Use Plenty Connect?")
  - Engine: [x] the words (en.json, new.json)
- Your places (new) · Settings › Places with its ⋮ menu · Pick on a map
  - Engine: [x] the list: add (the same spot within 2 km once), My location first, move, remove to the bin, bring back · search through BOM and Open-Meteo (`bom::parse_search`, `openmeteo::parse_search`)
- Enter coordinates or paste a map link · Look up this short link? · Import from Plenty Maps · Use your location? and the progress window · Share with someone (QR and Send another way)
  - Engine: [x] every map-link form, short links that need a look and whose they are, a spot in a page, names in links (`maplinks`) · My location moves after 2 km, fix ages · the `geo:` link and share text (`place::geo_link`, `share_text`)
- Connection check · Settings and every page in §7 · Weather widgets · Set up the widget · Recycle bin
  - Engine: [x] the seven services, marks, details, summary, Copy results (`check`) · every setting, its choices and words (`settings::choices`) · the widgets' choices (`settings::WidgetPrefs`) · the bin kind `weather_place`

## Features (from the website listing, checked against the code)

- [ ] Today: the next hour, the next 24 hours, the week ahead, the tiles (§5.3)
  - Engine: [x] all of it, from saved answers
- [ ] Hourly chart and list; Week with every day's rain, wind, UV, humidity, sun and fire danger
  - Engine: [x] the hours and days with every value (the chart is Plenty Core's)
- [ ] Live radar from BOM: nearest or picked radar, 64/128/256/512 km, BOM's map, towns and rings, an hour played back, pinch to zoom
  - Engine: [x] the 67 radars and their corners (`data/bom_radars.tsv`) · nearest within 600 km or the one picked · the ranges · an hour of pictures, at most 12, newest fetched first · the layers' names · where a place is on the picture (gnomonic) · keep 3 hours / 30 days · BOM's FTP as our own client without sockets (`ftp`: login, passive mode, listing, file, 450/550, size and time limits)
- [ ] Warnings for your places, notified when issued, emergencies through Do Not Disturb
  - Engine: [x] BOM's warnings, cancelled and expired left out, most serious first · the three levels · emergencies · told once per issue (`notify`)
- [ ] Places: My location, search, a point on a map, from Plenty Maps or any map app, coordinates; swipe between them; reorder, remove to the bin
  - Engine: [x] everything but the map and the swipe
- [ ] Share a place: QR code or the share sheet, nothing through a server
  - Engine: [x] the `geo:` link and the share text
- [ ] Sources: BOM first in Australia, then Open-Meteo (free, own key, own server), the model
  - Engine: [x] the requests for each choice (`forecast::requests`), the endpoints, the ten models, coordinates to 4 decimals, the key added only with My API key, an own server only on https
- [ ] Widgets: each with its place, now or 5 days, its background, kept up to date
  - Engine: [x] each widget's choices, 0.20.4's carried across exactly, Follow Widget style for new ones · `widget_every`
- [ ] Today's forecast for Plenty Clock (the provider), with its switch
  - Engine: [x] the row, columns, authority, permission and type exactly as 0.20.4 (`today`)
- [ ] Like the family: look, Settings order, bin, export, Permissions page, connection check; units from Format
  - Engine: [x] units from Format with Weather's wind and pressure (`units`) · the connection check · export
- [ ] Plenty Connect: places and settings, private, synced every 15 minutes and soon after a change
  - Engine: [x] both records both ways, `om_key`, `om_server`, `om_mode`, `selected` never sent · settings that just came aren't sent back · the marks · the server's hello · the refusals' words (`sync`)
- [ ] Sync with another device; folder sync
  - Engine: [x] the same two records, one id each (`sync::phone_records`)
  - App (17 Dec, after 0.21.0): [x] Sync with another device on Plenty Core's runner (`othersync`, `android::other_sync_here`): pairing by QR code with the six-digit check, the paired devices, pairings from the other Plenty apps here (and Weather's offered to them through its door), Sync now, Unpair (here or in every Plenty app), a background sync at the next whole interval; 0.20.4's pairings carried over from `<no-backup>/plenty_sync`; waits while joined to Plenty Connect · [ ] on two phones
- [ ] App lock, Hide from screenshots
- [ ] For tinkerers: settings as readable JSON, What's stored
  - Engine: [x] the settings' snapshot and rules (a file may only set `om_mode` back to public; this phone's keys never leave)
- [ ] Rain soon and the daily forecast notifications
  - Engine: [x] rain once per wet spell (dry 3 hours), the daily forecast in its 3-hour window, forgotten after 10 days, the words
- [ ] **New:** Backups · Your places from the title · notification buttons · shortcuts (Radar, Alerts, Add a place) and the Radar tile · the 48-hour chart · Widget style with Follow Widget style per widget
  - Engine: [x] the backup's content is Weather's own file (`data::export`; how many are kept is Plenty Core's) · Read the warning and Open radar on the notices · 48 hours · Follow Widget style

**Permissions:** `INTERNET`, `ACCESS_COARSE_LOCATION`, `POST_NOTIFICATIONS`, `ACCESS_NOTIFICATION_POLICY`, plus what Plenty Core's background work needs; `ACCESS_NETWORK_STATE`, `ACCESS_WIFI_STATE` and `CHANGE_WIFI_MULTICAST_STATE` for Sync with another device (0.20.4 had them through the family's sync library); the camera only if Transfer or pairing scans a code. No fine location and no storage permission.

**Notifications:** the four channels in §7.3, with the buttons in §6.2.
- Engine: [x] the four ids, names, descriptions, importance, Do Not Disturb (`notify::Channel`) · the buttons

**Home screen:** two widget looks with five backgrounds; three shortcuts; one tile.

**Import and export:** Weather's file (§9), the shared export with tick boxes, the settings file, Backups, Transfer.
- Engine: [x] Weather's file both ways, byte for byte with 0.20.4 (`tests/vectors/`) · 2 MB, 200 places, 2 km, never My location · the takeover (`takeover`)

**What syncs:** places (not My location) and settings (never the key, the server or the place showing). **What stays on the phone:** the weather, the radar pictures, My location, widgets, warnings already told, which place is showing.
- Engine: [x] "What this app sends" (Your places, Settings and colours) and the filter every sync path uses (`sync::Sends`) · the "Stays on this phone" note made from `phoneOnly` (a test checks they agree)

## The engine (§13 step 3, §14 unit tests)

- [x] Every reader against saved answers: real Open-Meteo forecast, air quality and search; BOM-shaped search, observations, daily, hourly, warnings and a warning's text (BOM refused this computer; see `tests/vectors/README.md`)
- [x] Putting the sources together, with one or more failing, broken answers, nothing yet
- [x] Map links: every app's form, short links needing a look-up, pages
- [x] Units, the words (every key the engine asks for exists; new words never replace 0.20.4's)
- [x] The radar picture corners and where a place falls
- [x] The FTP replies: the real 220 over 30 lines, the real session, 450/550, too big, too long
- [x] The takeover
- [x] Weather's file both ways
- [x] The settings rules (protected `om_mode`; this phone's keys never leave)
- [x] The today provider's row

## The app (15 Dec, built on the computer, not yet on the phone)

Each line of the inventory as the app now has it. A line gets its tick only once it's checked on the Pixel 9a.

- **Main screen:** TopBar with the place's name and ⏷ (opens Your places, spoken "Switch place"), "My location · 1 of 3", the big temperature with its picture, the two lines and dots on Today; the small line on the other tabs; the cog. Bottom bar Today · Hourly · Week · Radar · Alerts (Weather's own icons, converted). Sideways swipe changes place (not with No swiping, not while the radar is zoomed); a downward swipe at the top fetches again.
- **Today:** up to 3 warning cards in the three levels' tones (tap: Alerts with it open), "Today: …", "Fire danger: …", Rain in the next hour (five columns, spoken), Next 24 hours (sideways, Hourly ›), Next 7 days (range bars, warm colours, 14 days ›), the tiles two to a row in Today screen's order, the problems line (tap: connection check), the credits. First load: "Getting the weather…" with the bar moving until the first answer, then "2 of 5 weather services answered". Nothing came: "No weather yet", the words, What went wrong, Try again, Connection check; one more try by itself after 20 s.
- **Hourly:** the five chips (48dp, spoken with "showing"), LineBarChart over 48 hours with the day marker and "Swipe for 48 hours →" the first time; the list of 48 hours with each new day's label and the muted line.
- **Week:** 14 day cards, today open first, tap to open or close (spoken "open"/"closed"): words, the facts, the source; the foot naming the model.
- **Radar:** header card with Change (Which radar?, Always the nearest first, kept per place), ZoomPicture (BOM's layers under and over, the frame, the place's dot, pinch to 5×, double-tap), range chips (only the radar's views; kept, default 128), Timeline with Play/Pause and BOM's colour key, "Getting the radar pictures: 3 of 15", the problems, Radar isn't on (off or outside Australia), the credit.
- **Alerts:** "2 active for … · from BOM", each warning's card (tag in its tone, phase, title, Issued … · until …), Read the full warning / Hide the full warning (BOM's text, or the problem's words), none, off, Notify me about with Change (opens Notifications), the credit.
- **No places yet:** EmptyScreen, one line and Add a place (opens Your places).
- **First open:** one screen (icon, name, the promise, Start fresh, Bring in a backup, Join Plenty Connect, Read the privacy policy); Use Plenty Connect? when another Plenty app here is joined.
- **Your places:** ListPicker with search (BOM and Open-Meteo side by side), each place with its last weather kept, the one showing outlined with a tick, Add a place (Use my location only while there's none, Pick on a map, Enter coordinates or paste a map link, Import from Plenty Maps), "Change the order, share or remove", the footer.
- **Settings › Places:** search, each place's card with ⋮ (Share with someone · Move up · Move down · Remove in red), Remove's dialog (My location isn't put in the bin), Add a place, the note.
- **Adding:** Use your location? (0.20.4's words) then Android's question, the progress window ("Step 1 of 2: Finding where you are…", "Step 2 of 2: Finding the nearest BOM place…", Cancel), Location is off with Open location settings, not allowed; Pick on a map (OpenStreetMap's tiles kept 7 days, the attribution, drag, pinch, Zoom in/out, tap drops the pin, named after BOM's nearest place, Add); Enter coordinates (the clipboard's link filled in, the ⓘ words); Look up this short link? (Look it up · Paste a different link · Cancel, one request, Couldn't find the spot); Import from Plenty Maps; `geo:` links and shared text at the start.
- **Share with someone:** the QR code of the `geo:` link, Send another way (the share sheet: the name, the link, OpenStreetMap's link).
- **Connection check:** the seven lines filling in as each answers, the summary, Copy results, Done.
- **Settings:** Plenty Core's main page in the fixed order with Weather (Places · Weather sources · Weather units · Today screen · Connection check), Weather sources (API key and server only with their mode; the key typed hidden and sealed), Weather units (Format ›), Today screen (12 switches), Notifications (0.20.4's ⓘ words; Emergencies only while warnings are on; Do Not Disturb's page opened when needed), Permissions (Location, Notifications, Through Do Not Disturb, Battery, Internet), Make it yours with Widgets first (Weather widgets "2 on your home screen", Widget style, Add the Quick Settings tile), Privacy and security (App lock, Hide from screenshots with the one-time question, Going online, Share today's forecast), About (sources' credits and each crate), Plenty Connect (Your places · Settings and colours, Stays on this phone), Other ways to sync (another device over the Wi-Fi, the folder), Your data, Backups (with Restore from a backup), Recycle bin.
- **Widgets:** WeatherWidget (0.20.4's class and info), Now only / Now and the next 5 days, Follow Widget style / App colour / Dark / Light / See-through, Show when it was updated; set up as it's added (WidgetSetupActivity) and from Weather widgets; Add a widget asks the home screen; updated every hour (or as picked) by the `weather-widgets` job.
- **Notifications:** the four channels with 0.20.4's ids (Emergency warnings through Do Not Disturb when allowed), warnings told once per issue with Read the warning and Open radar, rain soon once per wet spell with Open radar, the daily forecast in its window; the check every `n_every` minutes (`plenty_weather_alerts`).
- **Shortcuts and the tile:** Radar (`radar`), Alerts (`alerts`), Add a place (`add_place`); RadarTile opens the Radar tab.
- **Today door:** TodayProvider at `${applicationId}.today`, SHARE_TODAY, 0.20.4's type and columns (nulls where 0.20.4 had them), nothing when Share today's forecast is off.
- **Data:** the takeover in `Kept::open_on`, Plenty Connect's two records (`connect::round`), Weather's file both ways and Export everything, the settings file, Backups to a folder and Plenty Connect, Transfer between devices, the folder sync.

## On the Pixel 9a (15 Dec, `.debug` from GitHub's build)

Thirteen checks. Passed: 1 first open (Start fresh; Hide from screenshots is on until the one-time question is
answered, so the screen can't be captured until then) · 2 places: search (Open-Meteo's answered; BOM's didn't),
Use my location with the progress window, coordinates, a `geo:` link, Pick on a map with its pin and name · 3 a
point abroad named by Nominatim ("Greater London", "England, United Kingdom"), and by coordinates with OpenStreetMap
off · 4 Today (next hour, 24 hours, 7 days, tiles, problems line, credits) · 5 Hourly (chips, 48-hour chart, list,
pull down) · 6 Week (a day open) · 7 Radar over BOM's FTP (picture, place's dot, ranges, timeline, play) and
Radar isn't on outside Australia · 8 Alerts (none, Notify me about) · 9 sideways swipes between places · 10
Settings in the fixed order, Weather sources, Privacy and security with Going online (OpenStreetMap off hides Pick on
a map), Your data, Recycle bin (remove, bring back) · 11 the connection check · 12 the Alerts shortcut and the four
channels with 0.20.4's ids · 13 places, settings and the last weather kept across a restart.

Fixed from the phone: the Radar tab froze the app (the kept lock taken twice in `radar::show_frame`); an open day on
Week didn't push the next down; the problems line ran off both sides; a tab opened where the last one was scrolled;
the connection check's ✕ was a box (not in the font); first open's logo was a white square (the fix not seen yet: a fresh first open hides from screenshots); Going online's switches
didn't say what they're for; Use my location stalled when location was allowed meanwhile; "0 of 0 weather services"
before the asking starts; Pick on a map's zoom buttons half off screen and Add below it (Plenty Core, weather-core3).

Not checked: the takeover over a real 0.20.4 (its debug build won't install beside Declan's Plenty apps, which own
the shared SHARE_PAIR permission) · widgets and the Quick Settings tile (Declan's home screen) · Do Not Disturb
access · the background check's notifications (WorkManager won't run its periodic job early) · the today door
(debug builds can't hold SHARE_TODAY) · Export, Backups, the folder sync (Android's file picker would write to
Declan's storage) · Plenty Connect · BOM's own answers (BOM didn't answer this house tonight; Weather fell back to
Open-Meteo and said so) · pinch on the radar and the map (adb can't pinch).
