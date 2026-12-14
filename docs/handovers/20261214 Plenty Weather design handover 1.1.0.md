20261214 · Plenty Weather design handover · 1.1.0

# Plenty Weather: design handover for the Rust rewrite

**For:** Claude Code, building Plenty Weather again in Rust on Plenty Core. **From:** the Plenty Weather design chat, 14 December 2026. The chat read the repo (`main` at 0.20.4, commit 2cd10cb, and the `ci-results` screenshots in `screens-p3-weather-0204/`), the Standard 2.4.0, the app layout sheet 1.0.0, the new-app starter 2.4.0, the Plenty Calculator design handover 1.0.0, Plenty Core's look changes 1.2.0, Plenty Core's `docs/STATUS.md` and guide, the app's card and Declan's past Weather chats. **Replaces:** `20261212 Plenty Weather rewrite handover 1.1.0.md` and this handover's 1.0.0 (if it reached the inbox); move both to `9-Old/`.

**New in 1.1.0 (Declan, 14 December 2026: "make sure the app icons, settings icons and everything else is standard"):** every icon is now Plenty Core's own or Weather's own converted by Plenty Core's tool. Three Weather icons that clashed with the shared set are redrawn (§5.13). The bottom bar keeps the accent pill every app has; 1.0.0's light pill is withdrawn. Section labels are in the accent, the header card's icon sits on the app colour, outlined buttons have an accent edge, off switches are outlined, the ⋮ menu is words only, and the empty screen and first open are laid out as Plenty Core's own pieces. The pictures are redrawn to match.

Weather is in turn 5 of 14 (with Wallet, Warranty and Budget: ordinary records, files by hash, charts, receipts). Charts, a zoomable radar picture, a point-on-a-map picker and rough location are first needed here. Build each in Plenty Core first (Standard §17 rule 9), not in the app.

## Contents

1. Read this first
2. Decisions Declan made (14 December 2026)
3. The app: what stays the same
4. Today's app against the Standard: every difference and its fix
5. The screens
6. The new parts
7. Settings
8. Weather data: sources, rules the engine must keep
9. Data: what's kept, the takeover, sync, import and export
10. Inventory: the definition of done
11. Crates
12. For Plenty Core and the Plenty Connect chat
13. Order of work
14. Checks
15. Still open
16. Pictures and where the files go

---

## 1. Read this first

- **Rules that never bend:**
  - No Claude credit anywhere: no `Co-Authored-By`, no `Claude-Session`, nothing in commits, PRs, notes, files or comments.
  - Commits as `Declan Plenty <support@plentysoftware.org>`.
  - Hold new ideas and bugs in `docs/STATUS.md` under Held until Declan says "go".
  - Plain Australian English, "people" never "users".
  - Every document for Declan is named `YYYYMMDD Title X.Y.Z`, with the same as its first line.
  - Exact copy-paste commands with real values.
- **Outline first.** Before writing code, give Declan the rewrite outline (Standard §17 rule 7): what you'll build, in what order, the crates, how long. Wait for his go. This handover is what the outline is built from.
- **Our own code.** Today's Kotlin is a guide to what the app does. Don't copy it or any other project's code (Fossify, osmdroid, OkHttp, Socket Weather). BOM's and Open-Meteo's addresses and answer shapes are facts, not code. The ids in §9 must stay exactly as they are.
- **Android first.** No iPhone work, designs or documents.
- **Click-testing** is Declan's, on his Pixel 9a. Run every code check yourself, fully.
- **Pictures:** the mock-ups are in `4-Apps/Weather/Designs/` (list in §16). They're drawn in the true black theme, the default, with an Australian region (°C, km/h, mm, hPa). Where a screen has no picture, today's app is the design, as §5 describes, and today's screenshots are on `ci-results` in `screens-p3-weather-0204/`. **Note:** those screenshots were taken with a US region (°F, mph). That's the emulator, not the app.

## 2. Decisions Declan made (14 December 2026)

| Decision | Why |
|---|---|
| **The top bar's title stays the place's name** ("Bohle Plains ⏷", with "My location · 1 of 3" under it), not the tab's name | The place is what every tab is about. It's an exception to Standard §5.1, which goes to the Plenty Connect chat (§12). |
| **Your places from the title** (new): tapping "Bohle Plains ⏷" opens a full-screen place picker | Like Calculator's Switch to. Today the tap opens the Places settings screen. |
| **Notification buttons** (new): a warning gets **Read the warning** and **Open radar**; Rain soon gets **Open radar** | Today notifications only open the app. |
| **Shortcuts and a Quick Settings tile** (new): icon shortcuts Radar, Alerts and Add a place; a tile "Radar" | Today there are none. |
| **48-hour chart** (new): Hourly's chart scrolls across two days | The website already says two days; the code draws 24 hours. |
| **The four new parts go into the rewrite release itself** | Like Calculator and Warranty: an exception to Standard §19.6. Build and check everything today's app does first, then add these before release. The release note says both. |
| **Widgets keep both looks**: Plenty Core's Widget style (Match the app, Light, Dark) sets the look for new widgets; each widget's setup can still pick its own background, See-through included | Nothing is lost: See-through is today's feature. |
| **BOM's radar pictures over our own small read-only FTP code**, not a crate | About 150 lines, BOM's file names only, hard time and size limits, no outside library. |
| **Keep the Socket Weather credit**, worded as where the knowledge came from | None of its code is in the rewrite, but it's how BOM's data was learned. |
| Approved earlier and still standing | BOM data wherever it may be used, plus Open-Meteo (free, your own key, or your own server). Radar is BOM's own pictures ("Live radar from BOM") with Plenty controls, no radar tile on Today. Warnings, rain soon and the daily forecast live in Notifications. The `weather` collection is always private: places and settings, never the weather. A loading bar on the first load. Links from every map app. Working widgets. |

## 3. The app: what stays the same

- **Name:** Plenty Weather · home screen "Weather"
- **App ID:** `org.plentysoftware.weather` (debug `.debug`), the same release key (alias `plenty-maps`), so it updates in place.
- **Colours:** app #1D5FA6 · accent #F5B82E. **Icon:** `Designs/Plenty Weather.svg`, unchanged (a sun and cloud on the app colour); keep the themed one-colour icon.
- **Version:** next after 0.20.4. Use **0.21.0 (beta)** unless Declan says otherwise. `VERSION_CODE` must go up (and per processor, as Calculator 0.21.1: version code × 10 + 1/2/3, arm64 highest).
- **Bottom bar:** Today / Hourly / Week / Radar / Alerts.
- **Plenty Connect:** the `weather` collection, always private; records `<personId>.places` and `<personId>.settings`, shapes unchanged (§9).
- **The one app whose point is online.** Its own requests are https only. BOM's radar pictures come over BOM's anonymous FTP (the only way BOM offers them). Plain http only to a Plenty Connect server on the person's own network, by Plenty Core's rule.
- **Addresses it talks to** (and nothing else; README privacy section and SECURITY.md list them):
  - `https://api.weather.bom.gov.au/v1` (BOM forecasts, observations, warnings, place search)
  - `ftp://ftp.bom.gov.au/anon/gen/radar` and BOM's radar transparencies (anonymous FTP)
  - `https://api.open-meteo.com`, `https://air-quality-api.open-meteo.com`, `https://geocoding-api.open-meteo.com`, or with a key `https://customer-api.open-meteo.com` and `https://customer-air-quality-api.open-meteo.com`, or the person's own Open-Meteo server (https only)
  - `https://tile.openstreetmap.org` (only while Pick on a map is open)
  - a short map link's own host (`maps.app.goo.gl`, `goo.gl/maps`, `maps.apple`, `apple.co`), only after the person says yes
  - their Plenty Connect server
  - **Drop:** the `radar-tiles.service.bom.gov.au` constant still in today's code. BOM switched that service off in 0.2.0's time and nothing uses it.

## 4. Today's app against the Standard: every difference and its fix

| # | Where | Today | The rewrite |
|---|---|---|---|
| 1 | First open | Four pages: Welcome ("Let's start"), a long privacy page ("I agree, carry on"), Bring in a backup?, Join your household server? ("Not now") | **One screen** (layout sheet page 7, `first_open`): icon, "Plenty Weather", the promise in three lines, **Start fresh** (main), **Bring in a backup**, **Join Plenty Connect** (second, outlined), "Read the privacy policy". **"Use Plenty Connect?"** shows instead when this phone already joined through another Plenty app. Then the empty screen (§5.2). |
| 2 | Top bar title | The place's name, tappable to Places | Kept as the place's name (Declan, §2), now with ⏷, opening **Your places** (§6.1). Spoken "Bohle Plains. Switch place". |
| 3 | Bottom bar | The tab you're on has an accent pill | **Unchanged:** `plenty-ui`'s `BottomBar` (an accent pill 56 × 30 with the icon in the dark on-accent colour), the same in every Plenty app. Weather's five tab icons are today's, converted (§5.13). |
| 4 | Warning banners (Today) and warning tags (Alerts) | Fixed pale colours (#FFD9CF, #FFE7A3, #D9361F) that glare in true black and aren't from the theme | A shared **warning card** in `plenty-ui` with three levels (severe, watch, information), each in every theme, with an icon **and** a word ("SEVERE THUNDERSTORM"), differing in lightness as well as hue (§5.2). |
| 5 | Settings main page | A big "⚙ Settings" title on the plain background; no header card; **no Backups row**; **Connection check** sitting under Help and About | The top bar holds "Settings" and the search bar, then the centred header card, then the rows (Calculator §7.1). **Backups** added: places and settings are people's things (Standard §9). **Connection check** moves into Weather's own section: Help and About is a fixed group. |
| 6 | Settings sub-pages | Back arrow only in the bar; header card, then the search bar | Page name and search bar in the top bar; header card under it (layout sheet page 5). |
| 7 | "Places" row | Opens a screen with no › | It gets the ›, like every row that opens a page. |
| 8 | Recycle bin | Its own style | `plenty-ui`'s `RecycleBin`: header card, **Bring it back** on each place, **Empty bin** red at the bottom behind a dialog. |
| 9 | Make it yours | "Light or dark: Follow phone", "Style", "True black in dark mode", "Use the Plenty Apps colours"; Widgets as a separate section row | As Plenty Core built it: **Widgets** at the top (Weather widgets ›, **Widget style**, Add the Quick Settings tile), then Theme (default True black; Follow phone only if carried over), App colour, Accent, Same colours in every Plenty app; Style, Corners, Spacing kept; Names under the tabs (Weather has a bottom bar). |
| 10 | About | Fossify credited; Privacy not last; OkHttp and osmdroid credited | Version (tap to copy) · Made by Plenty Software · GPL-3.0 · Source code · What's new · Credits · **Privacy last**. Credits: BOM, Open-Meteo (CC BY 4.0), OpenStreetMap contributors, Socket Weather (as knowledge, §7.4), and each crate (§11). No Fossify, OkHttp or osmdroid: none of their code is in the rewrite. |
| 11 | Sync words | "Sync with your other phone", "Move to a new phone", "Bring in" | Plenty Core's: "Sync with another device", "Transfer between devices", "Bring in a copy" (look changes 1.2.0). |
| 12 | Radar controls | The range buttons (64 / 128 / 256 / 512) float over the picture and cover it while it loads | A row of four range chips under the picture, the chosen one filled in the accent (§5.6). |
| 13 | Hourly rows | Rain amount sits with the chance and wraps ("40% · 0.4 mm" over two lines) | The chance alone in the accent; the amount moves to the start of the muted line ("0.4 mm · 26 km/h NE"). |
| 14 | Hourly chip "Temp and rain" | Shortened word | "Temperature and rain". |
| 15 | Warning cards and banners colours in code | Hard-coded hex | From `plenty-ui` (#4). No size, colour or corner typed into the app. |
| 16 | Listing words (website) | "rain in the next two hours" | The code shows the next **hour** (15-minute steps). The listing is wrong: fix it (§12). The 48-hour chart (§6.4) makes "a chart of the next two days" true. |
| 17 | Attribution | Credits at the foot of Today and in About only | Each source is credited where its data shows (§7.5). |
| 18 | Icons | Weather's own drawables, the shared Kotlin row icons, and three Weather row icons that look like shared ones (Weather sources and Connection check share Your data's cylinder; Weather units is the ruler Plenty Core now uses for Format) | Plenty Core's icon set for every shared icon; Weather's own converted with `tools/icons/convert.py --from`; three new Weather icons (§5.13). |
| 19 | No places yet | A title, two lines and two buttons in a card | `plenty-ui`'s `EmptyScreen`: one line and one button (§5.2). |
| 20 | Section labels, header card, buttons, switches, ⋮ menu | Mixed | As `plenty-ui` draws them (§5.13). |

## 5. The screens

**The frame every screen shares:**
- the top bar in the app colour, edge to edge, curved bottom corners, behind the status bar
- rounded cards on the plain background
- the bottom bar in the app colour with curved top corners on the main screen
- no light/dark toggle anywhere

Everything comes from `plenty-ui`. Nothing is typed into the app.

**Swipe sideways** anywhere on Today, Hourly, Week and Alerts goes to the next or previous place (not while the radar picture is zoomed in). It's off when Accessibility › No swiping is on; the place picker and the dots do the same. **Pull down** refreshes on Today, Hourly, Week and Alerts. Tapping the tab you're on scrolls Today back to the top.

### 5.1 The main screen's top bar (all five tabs)

- **Title:** the place's name with ⏷ (opens Your places, §6.1). Settings cog at the right, always last.
- **Line under it:**
  - "My location · 1 of 3" for My location
  - "2 of 3" for other places
  - the place's area ("QLD 4817") when there's only one place
- **Today tab (big):** the temperature (76 sp), the condition picture, "Partly cloudy · feels like 38°" (bold), "High 34° · Low 24° · Updated 8 min ago" ("Updating…" while new weather is on its way).
- **Other tabs (small):** "33° · Partly cloudy · Updated 8 min ago".
- **Dots** for the places when there are two or more: the chosen one wide. Each dot is a 24 × 24 target, names its place, and "showing" for the chosen one.
- **Spoken:** "33°, Partly cloudy · feels like 38°. High 34°, Low 24°, Updated 8 min ago".

### 5.2 No places yet (`Designs/20261214 Plenty Weather No places yet.png`)

Top bar "Weather" with the cog. `plenty-ui`'s `EmptyScreen`, centred: one line, "Where would you like the weather? Use where you are, or search for a town, suburb or postcode.", and one button, **Add a place**, which opens Your places (§6.1). Use my location sits at the top of its Add a place list while there's no My location yet, and its search box is focused. The bottom bar shows. (Today's two buttons become one, as the Standard's empty screen asks; nothing is lost, as both are one tap further in Your places.)

### 5.3 Today (`Designs/20261214 Plenty Weather Today.png`)

One long page, top to bottom:

1. **Warnings:** up to 3 warning cards (§4 #4), each "TAG · title · area · until 4:30 pm"; tap opens Alerts. Spoken "Warning: …. Opens Alerts."
2. **Today's words:** "Today: " plus BOM's (or the model's) day text. "Fire danger: Moderate" under it when the Fire danger tile is off.
3. **Rain in the next hour:** shown when there's next-hour data. Title "Rain in the next hour"; on the right "No rain in the next hour", "Raining now" or "Rain from about 3:40 pm"; 5 bars in 15-minute steps (Now, +30 min, +60 min).
4. **Next 24 hours:** a sideways row of 24 hours: time ("Now" first), picture, temperature, chance of rain (shown from 5%). **Hourly** on the right opens the Hourly tab.
5. **Next 7 days:** day, picture, chance, low, a low-to-high bar on the week's range (warm colours for warm days), high. **14 days** on the right opens Week.
6. **Tiles,** two to a row, in the order of Settings › Today screen; a tile with nothing for a place is left out. Each: title, value, a thin meter, a short line.
   - Wind ("22 km/h NE", "Gusts 35 km/h")
   - Rain ("1–5 mm" or "None", "60% chance today · 0.4 mm since 9 am")
   - Air quality ("18 · Good", "PM2.5 6 µg/m³")
   - Humidity ("68%", "Dew point 26°")
   - UV index ("13 · Extreme", "Protect 8:10 am–4:40 pm")
   - Visibility ("10 km", Clear / Some haze / Poor)
   - Pressure ("1009 hPa")
   - Feels like ("38°", "Humidity makes it warmer" / "Wind makes it cooler" / "About the same as it is")
   - Sunrise and sunset (the sunset time; "Sunrise 5:39 am · 13 h 13 min of light")
   - Moon (phase name, "21% lit")
   - Fire danger (BOM's rating, "From BOM")
   - Pollen (Europe only: "Grass … · trees …")
7. **A problems line** when some sources failed: "Couldn't reach … just now. Showing the last weather from there. Pull down to try again, or tap here for a connection check."
8. **Credits** (§7.5).

**First load:** a card "Getting the weather…" with a progress bar and "2 of 5 weather services answered" (the bar starts as moving until the first answer). The screen fills in as answers arrive. A screen already showing weather isn't redrawn on each answer, so it doesn't jump while being read. **Nothing came:**
- "No weather yet"
- "None of the weather services answered. Check the phone is online, then try again." plus "What went wrong: …"
- **Try again** (main) · **Connection check** (second)

It tries once more by itself after 20 seconds.

### 5.4 Hourly (`Designs/20261214 Plenty Weather Hourly.png`)

- **Chart card:** chips **Temperature and rain** · Wind · UV · Humidity · Feels like (the chosen one filled in the accent; each 48dp tall to tap; spoken with "showing"). The chart: the chosen measure as a line, with chance of rain as bars under it (temperature only), labels every 3 hours, a dashed line and the day's name where the next day starts ("Tue 15"). **48 hours, scrolled sideways** (§6.4). Legend: "Temperature · Chance of rain".
- **List card:** every hour of the 48:
  - the time ("Now" first), picture, temperature
  - the chance of rain in the accent
  - a muted line: the rain amount when 0.1 mm or more, then wind and direction, then UV (from 1), then humidity
  - a small grey label for each new day ("Tuesday 15 December")
  - each row is 48dp, spoken in full

### 5.5 Week (`Designs/20261214 Plenty Weather Week.png`)

Every day as its own card (14 days): day ("Today", "Tue 15"), picture, chance, low, range bar, high. Tap opens or closes the day; today opens first. Spoken "open" or "closed".

**Open day:**
- the day's words
- facts in threes: Rain, Chance, Wind, UV, Humidity (range), Sun (rise – set), Fire danger
- the source: "BOM forecast", or "Weather models (Best match)"

**Foot,** when any day comes from the models: "The first 7 days are BOM's forecast. The days after come from weather models (Open-Meteo, Best match), which are less certain the further out they go." Name the model in use.

### 5.6 Radar (`Designs/20261214 Plenty Weather Radar.png`)

- **Header card:** "Live radar from BOM" · "Townsville (Hervey Range) · 128 km" · **Change** (opens "Which radar?": "The radars nearest Bohle Plains, closest first", with **Always the nearest** first). The pick is kept per place.
- **The picture:**
  - BOM's own background, topography, towns and range rings, BOM's rain pictures for the last hour, BOM's top layers, and a dot for the place.
  - Pinch to zoom up to 5×, drag to look around, double-tap to fit again. While zoomed it keeps the drag, so it doesn't change places.
  - Spoken "BOM rain radar, Townsville, 128 km, 2:45 pm".
- **Range chips** under it: 64 km · 128 km · 256 km · 512 km (only the ranges that radar has; the choice is kept, default 128).
- **Playback card:** Play / Pause (filled accent, 48dp), a timeline with a handle, the picture's time; it holds on the newest picture a little longer. BOM's colour key: "Light" … "Heavy, hail".
- **Foot:** "Radar pictures © Bureau of Meteorology".
- **Loading:** "Getting the radar pictures: 3 of 15", newest first so the latest shows while the rest arrive. Layers are kept 30 days and pictures 3 hours, so coming back is quick, and nothing is fetched again unless stale.
- **Problems:**
  - "Couldn't get BOM's radar pictures: …"
  - "Townsville has no recent pictures. The radar may be down for maintenance: tap Change to pick a nearby radar."
  - "There's no BOM radar near this place."
- **Off or outside Australia:** card "Radar isn't on" and "The rain radar is turned off in Settings › Weather sources." or "The rain radar uses BOM's radars, which cover Australia. It isn't available for places outside Australia yet."
- The 248 radars and their picture corners: today's `app/src/main/assets/bom_radars.tsv` (BOM's coordinate files; facts, keep the file).

### 5.7 Alerts (`Designs/20261214 Plenty Weather Alerts.png`)

- "2 active for Bohle Plains · from BOM", then a card per warning:
  - the tag (warning card level, §4 #4) and the phase on the right ("Update", "New")
  - the title, "Issued Mon 12:56 pm · until Mon 4:30 pm"
  - **Read the full warning** (fetches BOM's text as plain words, paragraphs kept), and **Hide the full warning** to close it
  - if the text fails: "Couldn't get the warning's full words just now. Try again in a moment, or see bom.gov.au."
- **None:** "No warnings right now" · "BOM has no active warnings for this place. You'll get a notification if one is issued."
- **Off or outside Australia:** "Warnings come from BOM, which covers Australia. They're off, or this place is outside Australia."
- **Notify me about** card, with **Change** opening Settings › Notifications. It sums up what's on ("Warnings for your places, emergencies get through Do Not Disturb, rain starting soon, the day's forecast each morning", or "Nothing: notifications are off").
- **Foot:** "Warnings: Bureau of Meteorology".

### 5.8 First open (`Designs/20261214 Plenty Weather First open.png`)

- The icon, "Plenty Weather", and: "Your places and settings stay on this phone. Weather asks the Bureau of Meteorology and Open-Meteo about the places you add, straight from your phone. No account, no ads and no tracking."
- Laid out as `plenty-ui`'s `FirstOpen`: the icon (96, on the app colour), name and promise centred; the buttons at the foot: **Start fresh** (filled) · **Bring in a backup** (outlined) · **Join Plenty Connect** (outlined, with the one-colour Plenty Connect logo, as the layout sheet's page 7) · "Read the privacy policy" (opens `https://apps.plentysoftware.org/privacy/` and stays here). Plenty Core's one-screen first open has two buttons today; the third is a Core gap (§12).
- Then the empty screen (§5.2). Location is asked for only when **Use my location** is tapped.

### 5.9 Settings › Places (`Designs/20261214 Plenty Weather Settings Places.png`)

- **Top bar:** back, "Places", search bar "Search a town, suburb or postcode".
- **Your places:** a card per place (pin, name, area; My location says "My location · follows the phone"), each with a ⋮. The ⋮ menu is `PlentyMenu`, words only (no icons): Share with someone · Move up · Move down · **Remove** (red).
- **Remove:** dialog "Remove Cairns?" · "It goes to the recycle bin for 30 days, so you can put it back." My location isn't put in the bin.
- **Add a place:** Use my location · Pick on a map · Import from Plenty Maps · Enter coordinates or paste a map link.
- **Note:** "Your location is only looked up while Weather is open and never leaves your phone, except as the place the weather is asked about."
- **Search:**
  - BOM's places and the world's (Open-Meteo), asked at the same time; then each BOM place's point, all at once
  - "Searching…", "Places found", "Nothing found. Try a postcode or a nearby town."
  - the same spot twice (within 2 km) isn't added again
  - "Added Cairns"

### 5.10 Adding a place: the steps (unchanged)

- **Use my location:**
  - "Use your location?" with the reason (today's words), then Android's rough-location request
  - a progress window, "Step 1 of 2: Finding where you are…", then "Finding the nearest BOM place…", "Adding it…", with Cancel
  - a position from the last half hour is used straight away; otherwise every location source is asked at once and the first answer wins; failing that, a position from the last day
  - **Problems:** "Location is off" (with **Open location settings**), "Couldn't find your location. Check location is on, or search for your suburb instead.", "Location wasn't allowed. You can still search for your suburb."
  - **My location follows the phone:** once per open, if it moved more than 2 km, the place moves and the weather is fetched again. No background location: background checks use where the phone last was while the app was open.
- **Pick on a map** (`Designs/20261214 Plenty Weather Pick on a map.png`): §6.5.
- **Enter coordinates or paste a map link:** a dialog with the clipboard's link filled in when it has one; hint "-19.31, 146.73 or a map link", the ⓘ text, "There's no place in that. Try coordinates like -19.31, 146.73."
- **Short links:**
  - "Look up this short link?" with **Look it up** and **Paste a different link** (today's words)
  - one request to the link's host, only after yes
  - on failure, "Couldn't find the spot"
- **Import from Plenty Maps:** the three steps (open Saved and tap the place · tap Share · pick Weather), "Any map app that can share a place works the same way.", **Open Plenty Maps** (or **Get Plenty Maps** with "Plenty Maps isn't on this phone…").
- **From another app:**
  - `geo:` links and shared text open Weather and add the place
  - the parser reads coordinates in every common form, `geo:`, Google Maps, Apple Maps, OpenStreetMap, Waze, HERE, Bing, OsmAnd, Organic Maps and CoMaps, the same patterns as today's `MapLinks` (write our own from that list of forms)
  - if there's no place in it: "There's no place in what was shared. Try sharing a location or a map link."
- **Naming:** BOM's nearest place in Australia, the phone's own geocoder elsewhere, else the coordinates; gives up after 6 seconds and names it on the next open.

### 5.11 Share a place (unchanged)

From the place's ⋮: **Share with someone** shows a QR code (a `geo:` link with the name, which any phone's camera opens in a map app or in Weather) and **Send another way** (the share sheet: the name, the `geo:` link and an OpenStreetMap link). Nothing goes through a server; the weather isn't sent.

### 5.12 Connection check (unchanged words)

A dialog: "Asks each service Weather uses, for Cairns, and shows how long each one took." Then one line per service, each with a tick or cross and the time or reason:
- Internet
- BOM forecasts
- BOM place lookup
- Open-Meteo
- Air quality
- BOM radar pictures
- Your location

Then the summary: all good, slow, or some failed (today's three lines). **Copy results** · **Done**.

### 5.13 Icons and the shared pieces

**Plenty Core's icons** (`crates/plenty-ui/ui/icons/`), used as they are:
- the six-tooth `gear` (Settings cog), `back`, `chevron` (›, and turned 90° for the title's ⏷), `search`, `more`, `check`, `plus`, `info` (ⓘ)
- the Settings main page rows: Plenty Connect `plenty-connect` · Other ways to sync `sync` · Your data `data` · Backups `backup` · Recycle bin `bin` · Notifications `bell` · Permissions `shield` · Make it yours `palette` (the paintbrush) · Accessibility `accessibility` · Language and region `language` · Format `format` (the ruler) · Privacy and security `lock` · Help `help` · Send feedback `feedback` · About `about`

**Weather's own**, converted from today's `res/drawable/w_ic_*.xml` with `tools/icons/convert.py --from app/src/main/res/drawable w_ic_ <app icons folder>` (never edited by hand): `today`, `hourly`, `week`, `radar`, `alerts` (the tabs and shortcuts), `place`, `my_location`, `map`, `link`, `import` (places), `tiles` (Today screen), `widget`, `play`, `pause`, `up`, `down`.

**Weather's own, redrawn** (Declan, 14 December 2026), because each looked like a shared icon on the same page. This is the same reason Plenty Core redrew Format. The files are in `Designs/` (`Plenty Weather icon Weather sources.svg`, `… Weather units.svg`, `… Connection check.svg`), white line icons on a 24 grid, 2 wide, round ends, like the rest:

| Row | Was | Now | Why |
|---|---|---|---|
| Weather sources (row and page header) | `w_ic_sources`, a cylinder | three stacked layers | It was Your data's cylinder |
| Weather units | `w_ic_units`, a ruler | a gauge with a needle | Format now has the ruler |
| Connection check | `w_ic_sources` again | a pulse line | It shared Weather sources' icon (and so Your data's) |

The three SVGs (also in the files):
```
sources: <path d="M12 3l9 4.5-9 4.5-9-4.5z"/><path d="M3 12l9 4.5 9-4.5"/><path d="M3 16.5l9 4.5 9-4.5"/>
units:   <path d="M4.2 17.5a9 9 0 1 1 15.6 0"/><path d="M12 14l4-5"/><circle cx="12" cy="14" r="1.6"/><path d="M12 5.5v1.5M6.5 8.5l1 1M17.5 8.5l-1 1"/>
check:   <path d="M2.5 12h4l2.5-6 4.5 12 2.5-6h5.5"/>
```

**The weather pictures** (conditions) are drawn in colour as today's `ConditionIcon`: a gold sun #F5B82E with a #E09A12 edge (rays when clear), clouds #FFFFFF and #C9D3DF on dark bars and in dark themes (#B8C6D8 and #7D8DA3 on light), rain #4A90E2, a cream moon #E8E2C8, lightning in the sun's gold.

**The shared pieces as `plenty-ui` draws them** (and as the pictures now show):
- section labels above cards in the accent, bold (`SectionTitle`)
- the header card: the page's icon in white on an app-colour tile, the name, one quiet line (layout sheet page 5)
- rows: an accent icon on the main page only, the value in the accent, › only on rows that open a page (not on a choice)
- buttons: main filled in the accent; second outlined with an accent edge; destructive in red words
- switches: on is filled accent; off is outlined
- chips: the chosen one filled in the accent
- the colour rows: a 32 dp swatch with a thin quiet ring
- the ⋮ menu: words only, a tick on the current choice, red for Remove

## 6. The new parts

Build these after everything else checks out (§13).

### 6.1 Your places, from the title (`Designs/20261214 Plenty Weather Your places.png`)

A sub-screen, built on `plenty-ui`'s picker (§12, Plenty Core 1):

- **Top bar:** back · "Your places" · search bar "Search a town, suburb or postcode". Typing searches as Places does (§5.9) and offers the results to add.
- **Your places:** a card each: an icon (an arrow for My location, a pin for the rest), name, area or "My location · follows the phone", the last weather kept for it (picture and temperature, from what's already on the phone; nothing is fetched to fill this; left blank when there's none). The place showing has an accent outline and a tick.
- **Add a place:** Pick on a map · Enter coordinates or paste a map link · Import from Plenty Maps (and Use my location when there's no My location yet).
- **"Change the order, share or remove"** opens Settings › Places.
- Footer: "Or swipe sideways on the main screen to go between places."
- Tap a place: it shows, and the picker closes. Back: no change.

### 6.2 Notification buttons (`Designs/20261214 Plenty Weather Home screen.png`)

- **Weather warnings** and **Emergency warnings:** **Read the warning** (opens Alerts at that place, with that warning open) · **Open radar** (opens Radar at that place). Tapping the notification still opens Alerts.
- **Rain soon:** **Open radar**.
- **Daily forecast:** no buttons; tap opens Today at that place.
- The notifications' words stay as today:
  - warning: title BOM's short title, text "Bohle Plains: <full title>"
  - "Rain soon at Bohle Plains" · "Rain is expected from about 3:40 pm."
  - "Today at Bohle Plains" · the day's words joined with " · "

### 6.3 Shortcuts and the Quick Settings tile

- **Icon shortcuts** (hold the icon): **Radar** (id `radar`) · **Alerts** (id `alerts`) · **Add a place** (id `add_place`, opens Your places with the search focused). Each opens at the first place (or the place showing).
- **Quick Settings tile:** "Radar", subtitle "Weather", opens the Radar tab. Add it from Settings › Make it yours › Widgets › **Add the Quick Settings tile**.

### 6.4 The 48-hour chart

Hourly's chart covers the next 48 hours, scrolled sideways inside its card (about 24 hours visible). It has a dashed line and the day's name where the next day starts, and "Swipe for 48 hours →" under it the first time. The list under it covers the same 48 hours. Open-Meteo already returns them: ask for `forecast_hours=48` (or more) and keep what comes.

### 6.5 Pick on a map (Plenty Core piece, restyled)

Not new as a feature, but it's a new piece in Plenty Core (§12): today's used osmdroid.

- **Top bar:** back · "Pick on a map" · search bar.
- **The map:** OpenStreetMap's own tiles (`tile.openstreetmap.org`, with a proper app User-Agent as OSM's tile policy asks), drag and pinch, and **"© OpenStreetMap contributors"** always on the map (OSM's licence asks for it). It opens at the place showing.
- **Tap** drops the pin; "Tap the map where you want the weather first" if Add is tapped before. A bottom card shows the name (once found) and "−19.31, 146.70 · tap the map to move the pin", with **Add**.
- Tiles are cached in the app's own cache only.

## 7. Settings

### 7.1 The main page (`Designs/20261214 Plenty Weather Settings main page.png`)

Built by `plenty-ui`'s shared main page, in the fixed order. Top bar: back, "Settings", search bar "Search settings". Header card: the icon, **Weather**, "How Weather looks, where its weather comes from, and what it tells you". No words under rows; accent icons; › on rows that open a page.

1. **Plenty Connect · Other ways to sync**
2. **Your data · Backups · Recycle bin**
3. **Weather** (label): **Places · Weather sources · Weather units · Today screen · Connection check**
4. **Notifications**
5. **Permissions**
6. **Look and feel** (label): **Make it yours · Accessibility · Language and region · Format**
7. **Privacy and security**
8. ~~Advanced~~: none
9. **Help and About** (label): **Help · Send feedback · About**

### 7.2 Weather's own pages

All keys are in the `plenty_weather` file and keep their names (§9).

**Weather sources** (`Designs/20261214 Plenty Weather Settings Weather sources.png`). Header: "Weather sources" · "Pick where each kind of weather comes from. Your phone fetches it straight from the source, and nothing goes through Plenty." Each row's ⓘ keeps today's words.

| Section | Row | Values · default | Key |
|---|---|---|---|
| Forecasts | Forecast and written outlook | BOM / Open-Meteo · **BOM** | `src_forecast` (`bom`/`om`) |
| | Hourly and 14 days | Best match, BOM ACCESS-G, ECMWF IFS, ECMWF AIFS (AI), NOAA GFS, DWD ICON, Canada GEM, Japan JMA, UK Met Office, Météo-France · **Best match** | `om_model` (`best_match`, `bom_access_global`, `ecmwf_ifs025`, `ecmwf_aifs025_single`, `gfs_seamless`, `icon_seamless`, `gem_seamless`, `jma_seamless`, `ukmo_seamless`, `meteofrance_seamless`) |
| Right now | Current conditions | Nearest BOM station / Open-Meteo · **Nearest BOM station** | `src_now` |
| Maps and alerts | Rain radar | BOM / Off · **BOM** | `src_radar` (`bom`/`off`) |
| | Warnings | BOM / Off · **BOM** | `src_warnings` |
| Extras | Air quality and pollen | Open-Meteo / Off · **Open-Meteo** | `src_air` (`om`/`off`) |
| Open-Meteo | How to reach Open-Meteo | Free service / My API key / My own server · **Free service** | `om_mode` (`public`/`key`/`own`); **protected:** a file can only set it back to `public` |
| | API key (only with My API key) | "None" / "Added"; typed hidden | `om_key`, **this phone only** |
| | Server address (only with My own server) | "Not set" / the address; must start with https:// ("The address must start with https://") | `om_server`, **this phone only** |

Note at the foot: "Lightning, satellite and pollen outside Europe have no free source Weather can use yet. They're left out rather than shown wrong." Changing a source marks every place's weather to be fetched again, while what's kept still shows.

**Weather units.** Header: "Weather units" · "The units for wind and pressure. Each follows Format unless you change it here."
- **Wind:** "From Format: km/h" (or mph) / km/h / m/s / Knots / mph / Beaufort. Key `unit_wind` (`""`, `kmh`, `ms`, `kn`, `mph`, `bft`).
- **Pressure:** "From Format: hPa" (or inHg) / hPa / inHg / mmHg. Key `unit_pressure` (`""`, `hpa`, `inhg`, `mmhg`).
- **Temperature, rain and visibility** (label): the note "These follow Settings › Format, the same in every Plenty app…" and a **Format ›** row.

**Today screen.** Header: "Today screen" · "Pick the detail tiles under the forecast on Today. A tile with nothing to show for a place is left out." Section **Tiles:** a switch each, in this order:
- Wind, Rain, Air quality, Humidity, UV index, Visibility, Pressure, Feels like, Sunrise and sunset, Moon
- Fire danger (ⓘ "BOM's fire danger rating for the day. Australia only.")
- Pollen (ⓘ today's words)

All on. Key `tiles`: the ids in order (`wind,rain,air,humidity,uv,visibility,pressure,feels,sun,moon,fire,pollen`), comma-separated; those left out are hidden.

**Connection check:** §5.12, for the place showing.

**Places:** §5.9.

### 7.3 Notifications (`Designs/20261214 Plenty Weather Settings Notifications.png`)

Header: "Notifications" · "What Weather tells you about, and how often it checks."

| Section | Row | Values · default | Key |
|---|---|---|---|
| Warnings | Weather warnings | switch · **on** | `n_warnings` |
| | Emergencies get through Do Not Disturb (only while warnings are on) | switch · **on** | `n_urgent` |
| | Which places | All my places / Only my first place · **All my places** | `n_places` (`all`/`first`) |
| | Check every | 15 minutes / 30 minutes / 1 hour / 3 hours · **30 minutes** | `n_every` (15, 30, 60, 180) |
| Rain and forecasts | Rain starting soon | switch · **on** | `n_rain` |
| | Daily forecast | Off, 6:00, 6:30, 7:00, 7:30, 8:00, 8:30, 9:00 (the region's clock) · **Off** | `n_daily` (minutes after midnight; −1 off) |
| Android | Android's notification settings | opens Android's page | — |

Every row keeps today's ⓘ words.

**Channels** (ids unchanged, so people's Android choices carry over):
- `weather_urgent` "Emergency warnings" (high; sounds through Do Not Disturb when `n_urgent` is on and allowed)
- `weather_warnings` "Weather warnings" (high)
- `weather_rain` "Rain starting soon" (default)
- `weather_daily` "Daily forecast" (low)

**Background checks:**
- Every `n_every` minutes, only with a network, for your places (or the first): new or renewed BOM warnings, told once per issue (a renewal with new words is told again).
- Rain about to start, once per wet spell: not again until it's been dry for 3 hours.
- The daily forecast at its time.
- Forget what was told after 10 days. Widgets get what was just fetched.

### 7.4 The shared pages, as they apply here

- **Plenty Connect:**
  - Kinds: **Your places** · **Settings and colours**.
  - Note (today's): "Plenty Connect keeps your places and Weather's settings, so a new phone gets them back and your phones show the same places. Only you can see them. The weather itself is never sent: each phone asks the weather services for itself."
  - Problems in today's words: "needs an update", "full", "private only", "not yours", "refused".
  - **Other ways to sync:** another device, and a folder, with places and settings.
- **Your data:**
  - Choose what to export (tick boxes: **Your places · Settings · Plenty Connect details**) · Choose what to import · Transfer between devices · Weather's own file (§9) · On this phone: What's stored · Reset all settings (red).
  - Note: "Your data is your places and Weather's settings. The weather itself isn't kept: it's fetched again for each place."
  - Reset leaves places alone.
- **Backups (new):** Plenty Core's scheduled backups: daily or weekly to a folder the person picks, locked with the backup password, the newest 8 kept, and an optional locked copy on Plenty Connect.
- **Recycle bin:** removed places (kind `weather_place`), each brought back whole. 30 days.
- **Permissions** (each with today's reason):
  - **Location** (rough only, while open)
  - **Notifications**
  - **Through Do Not Disturb** (notification policy access; opens Android's page)
  - **Battery** (unrestricted, so warning checks and widgets run on time)
  - **Internet** ("Android gives every app this one: it can't be turned off")
- **Make it yours** (`Designs/20261214 Plenty Weather Settings Make it yours.png`): §4 #9. Widgets section: **Weather widgets ›** (value "2 on your home screen") · **Widget style** (Match the app / Light / Dark · **Match the app**) · **Add the Quick Settings tile** (new, §6.3).
- **Privacy and security:**
  - App lock · Hide from screenshots
  - **Other Plenty apps** (label): **Share today's forecast** (switch, on, key `share_today`, today's ⓘ words)
  - Our promise
- **Language and region / Format:** shared. Temperature (°C/°F), rain (mm/in) and visibility (km/mi) come from Format; wind and pressure follow Format until changed in Weather units.
- **Help:** the repo's `#help`. **Send feedback:** shared. **About:** §4 #10, credits:
  - "Forecasts, observations, warnings and radar pictures: Bureau of Meteorology, for personal use"
  - "Models, air quality and place search: Open-Meteo (CC BY 4.0)"
  - "The map for picking a place: OpenStreetMap contributors"
  - "How to read BOM's data: learned from Socket Weather by Chris Horner"
  - one row per crate (§11)

### 7.5 Where each source is credited

| Source | Where |
|---|---|
| Bureau of Meteorology | the foot of Today; under the radar ("Radar pictures © Bureau of Meteorology"); the foot of Alerts ("Warnings: Bureau of Meteorology") and "from BOM" on its count line; "BOM forecast" in each open day on Week; the Fire danger tile ("From BOM"); About |
| Open-Meteo (CC BY 4.0) | the foot of Today ("Hourly detail, air quality and the next hour: Open-Meteo (CC BY 4.0)"); Week's day source line and foot note; About |
| OpenStreetMap contributors | on the map itself in Pick on a map; About |
| Socket Weather | About only |

### 7.6 Weather widgets and a widget's setup

**Weather widgets** (`Designs/20261214 Plenty Weather Settings Weather widgets.png`). Header "Weather widgets" · "The weather on your home screen."
- **Your widgets:** "Widget 1" · "Bohle Plains · 5 days" (or "Now only") per widget, opening its setup; or "No Weather widgets on your home screen yet. …"; then **Add a widget** (asks the home screen to place one; else the how-to dialog).
- **Keeping them up to date:** **Update widgets** (Every 30 minutes / Every hour / Every 2 hours / Every 3 hours / Only when Weather is opened · **Every hour**; key `widget_every`: 30, 60, 120, 180, 0) · **Update widgets now** ("Updating the widgets…").
- Note: "Tap a widget to open Weather at its place. Widgets follow Widget style unless you pick another background for one."

**Set up the widget** (`Designs/20261214 Plenty Weather Set up the widget.png`). Opens when a widget is added, and from the list. A live preview, then:
- **Place:** Your first place / My location / each place · **Your first place**
- **Look:** Now only / Now and the next 5 days · **Now only**
- **Background (changed):** **Follow Widget style** (new, the default for new widgets) / App colour / Dark / Light / See-through
- **Show when it was updated:** switch · **off**

Every change shows straight away; nothing to save; going back keeps the widget. Tapping a widget opens Weather at its place.

## 8. Weather data: sources, rules the engine must keep

- **All sources at once.** For one place, every source it needs is asked side by side (and a second place's too), each with a 6-second connect limit and a 15-second limit on the whole request, answers capped at 4 MB. IPv6 and IPv4 are tried side by side and the first wins. **This is what fixed the 10 to 15 minute first load in 0.2.0: it must not come back** (§12, Plenty Core 9).
- **Each source's last answer is kept on the phone**, so the app opens straight away with the last weather and works offline.
  - A source that fails keeps its last answer, and the screen says which part is old.
  - If nothing came back and nothing was kept, nothing is saved, so the next open tries again straight away.
  - Weather fresher than **10 minutes** isn't fetched again unless pulled.
- **BOM** (Australia only), the way BOM's own app reads it:
  - `/locations?search=` for search and the nearest place (BOM wants "lat,lon"; else a 7-character geohash)
  - `/locations/{6-char geohash}/observations`, `/forecasts/daily`, `/forecasts/hourly` and `/warnings`
  - the warning's full text from `/warnings/{id}` (HTML to plain words, paragraphs kept)
  - BOM's "date" is local midnight written in UTC
  - BOM's place for a point is looked up once and kept with the place
- **Putting them together:**
  - BOM's station for what it measures, the models for the rest
  - BOM's 7 days, then the models' days to 14
  - the next hour from Open-Meteo's 15-minute data
  - air quality (European AQI, PM2.5) and pollen (Europe) from Open-Meteo's air quality service
- **Open-Meteo:**
  - forecast and air quality from the chosen endpoint, with the key when there is one
  - place search from the geocoding service
  - coordinates rounded to 4 decimals (about 10 m) before they're sent
- **Units:** from Format and Weather units (§7.2). Rain amounts "1–5 mm", "up to 2 mm", or nothing when none is expected.
- **The words** for conditions, UV ("Extreme"), air quality ("Good"), pollen, moon phases and warning kinds: today's `Words.kt` lists (copy the words, not the code).
- **Moon:** the phase and how much is lit, worked out on the phone from the date (no request).
- **Times** in the place's own time zone (`tz` kept with the place), shown in the region's clock.
- **Weather pictures** drawn sharp at any size, fixed colours that read on any bar: a gold sun, grey-white clouds, blue rain, a cream moon, lightning, fog, snow, wind.
- **Radar** (§5.6): BOM's anonymous FTP in passive mode, read-only, our own code (Declan, §2):
  - `anon/gen/radar` for the pictures (`IDR{id}{res}.T.{yyyyMMddHHmm}.png`), and the transparencies for the background, topography, locations and range layers
  - only BOM's own file names asked for or accepted
  - a hard time limit on everything, and size limits on what comes back
  - pictures are gnomonic and centred on the radar; a point's place on a picture comes from the corners in `bom_radars.tsv`

## 9. Data: what's kept, the takeover, sync, import and export

**What today's app keeps.** The takeover reads these once, checks them, and moves them into Plenty Core's store. Old files are only read, never changed.

| File | Holds | Kept? |
|---|---|---|
| `shared_prefs/plenty_weather.xml` | the settings in §7 (keys as listed), `selected` (the place showing), `om_key`, `om_server`, and `was_*` (old unit choices, already moved to Format) | Settings: yes. `selected`, `om_key`, `om_server`: this phone only (`phoneOnly`), carried across, never exported or synced. `om_key` moves into Plenty Core's sealed storage, not the plain settings. `was_*`: read, not carried |
| `files/places.json` | `[{id, name, area, lat, lon, mine, geohash, tz}]` in order; My location has id `mine` | Yes, in order, ids unchanged |
| `files/weather/` | each place's last answers per source | No: fetched again on first open (the first open after the update shows the loading card for a few seconds) |
| `shared_prefs/plenty_weather_radar.xml` | `km` (the range, 64/128/256/512, default 128, in the settings file) and `radar_<placeId>` (a picked radar) | Yes |
| `shared_prefs/plenty_weather_widgets.xml` | per widget id: `place_<id>` (`first`, `mine` or a place id), `style_<id>` (`compact`/`forecast`), `bg_<id>` (`app`/`dark`/`light`/`clear`), `updated_<id>` | This phone's own; carried across exactly. A widget carried over keeps its background; only new widgets get "Follow Widget style" (`style`) |
| `shared_prefs/plenty_weather_seen.xml` | warnings already told about | Yes, so the update doesn't tell the same warning twice |
| `shared_prefs/plenty_weather_sync.xml` | sync marks (`places_changed`, `places_sent`, `settings_changed`, `settings_sent`) | Into Plenty Core's ledger as already sent, so nothing is resent on the first sync |
| Shared bin entries | kind `weather_place` (a place's JSON) | Plenty Core's bin takeover; keep the kind so old entries can be put back |
| Shared `Prefs` | the family look, lock, region | Plenty Core's takeover |

**Plenty Connect records** (Standard §19: nothing changes shape). Collection `weather`, private only, last change wins:
- `<personId>.places`: `{"kind":"places","changed":<ms>,"places":[{id,name,area,lat,lon,mine:false,geohash}]}`. Not My location; no `tz`.
- `<personId>.settings`: `{"kind":"settings","changed":<ms>,"weather":{…Weather's settings, never om_key, om_server or selected…},"look":{…the shared look, region, format and privacy choices people make…},"radarKm":128}`
- Settings that just came from another phone aren't sent straight back; only settings that differ from what was last sent or taken count.
- The server must list `weather` in `hello.collections`; otherwise show "Your Plenty Connect server needs an update before Weather can sync. Your places and settings stay on this phone until then." and send nothing.
- Phone and folder sync carry the same two records.

**Weather's own file** (readable both ways):
- Named `plenty-weather-YYYY-MM-DD-HHmm.json`: `{"app":"weather","version":1,"places":[…],"settings":{…}}`.
- **Import:**
  - refuses files over 2 MB or not `"app":"weather"` ("That isn't a Weather file")
  - adds up to 200 places, skipping any within 2 km of one already there, never as My location
  - takes only Weather's own settings, each checked against its allowed values
  - says "Added 3 places"
- Old files import into the new app, and new files into 0.20.4.

**Settings file:** the shared readable JSON. Rules:
- `om_mode` is protected (a file may only set it back to `public`); `selected`, `om_key` and `om_server` never travel.
- Allowed values as in §7 (unknown values are refused, not guessed); `n_every` is 15 to 1440.

**Today's forecast for other Plenty apps** (Plenty Clock reads it when a morning alarm stops; Clock stays Kotlin until its turn, so this must keep working Kotlin to Rust):
- A read-only content provider at `content://org.plentysoftware.weather.today/today`.
- Guarded by the signature permission `org.plentysoftware.permission.SHARE_TODAY`, declared exactly as today.
- One row for the first place, from the last forecast kept (nothing is fetched): columns `place`, `temp`, `high`, `low`, `rain` (0–100), `summary` (a few lowercase words), `unit` (`C`/`F`), `updated` (ms), `warning` (BOM's most serious, or empty).
- No rows when there's no forecast or Share today's forecast is off.
- A shell piece (§12).

**Intents kept:**
- the launcher activity's `geo:` VIEW and `text/plain` SEND filters
- the extras `tab` (`today`, `hourly`, `week`, `radar`, `alerts`) and `place` (a place id), used by widgets and notifications
- `APPLICATION_PREFERENCES` through the `.SettingsEntry` alias
- the widget's class and its configure activity's class names (one-line stubs), so placed widgets survive

**Limits:**
- names 80 characters, areas 120
- import 2 MB and 200 places
- radar pictures kept 3 hours, layers 30 days
- weather answers 4 MB each

## 10. Inventory: the definition of done

Copy this into `docs/REWRITE.md` and tick each one off against the new app.

**Screens:**
- the main screen: the top bar, big and small
- Today, with warnings, loading and nothing-came states
- Hourly (48 hours) · Week (14 days, a day open) · Radar (with Which radar?, loading, off and outside Australia) · Alerts (with none and off)
- No places yet · First open (and "Use Plenty Connect?")
- Your places (new) · Settings › Places with its ⋮ menu · Pick on a map
- Enter coordinates or paste a map link · Look up this short link? · Import from Plenty Maps · Use your location? and the progress window · Share with someone (QR and Send another way)
- Connection check · Settings and every page in §7 · Weather widgets · Set up the widget · Recycle bin

**Features (from the website listing, checked against the code):**
- [ ] Today: the next hour, the next 24 hours, the week ahead, the tiles (§5.3)
- [ ] Hourly chart and list; Week with every day's rain, wind, UV, humidity, sun and fire danger
- [ ] Live radar from BOM: nearest or picked radar, 64/128/256/512 km, BOM's map, towns and rings, an hour played back, pinch to zoom
- [ ] Warnings for your places, notified when issued, emergencies through Do Not Disturb
- [ ] Places: My location, search, a point on a map, from Plenty Maps or any map app, coordinates; swipe between them; reorder, remove to the bin
- [ ] Share a place: QR code or the share sheet, nothing through a server
- [ ] Sources: BOM first in Australia, then Open-Meteo (free, own key, own server), the model
- [ ] Widgets: each with its place, now or 5 days, its background, kept up to date
- [ ] Today's forecast for Plenty Clock (the provider), with its switch
- [ ] Like the family: look, Settings order, bin, export, Permissions page, connection check; units from Format
- [ ] Plenty Connect: places and settings, private, synced every 15 minutes and soon after a change
- [ ] Sync with another device; folder sync
- [ ] App lock, Hide from screenshots
- [ ] For tinkerers: settings as readable JSON, What's stored
- [ ] Rain soon and the daily forecast notifications
- [ ] **New:** Backups · Your places from the title · notification buttons · shortcuts (Radar, Alerts, Add a place) and the Radar tile · the 48-hour chart · Widget style with Follow Widget style per widget

**Permissions:** `INTERNET`, `ACCESS_COARSE_LOCATION`, `POST_NOTIFICATIONS`, `ACCESS_NOTIFICATION_POLICY`, plus what Plenty Core's background work needs; the camera only if Transfer scans a code. No fine location and no storage permission.

**Notifications:** the four channels in §7.3, with the buttons in §6.2.

**Home screen:** two widget looks with five backgrounds; three shortcuts; one tile.

**Import and export:** Weather's file (§9), the shared export with tick boxes, the settings file, Backups, Transfer.

**What syncs:** places (not My location) and settings (never the key, the server or the place showing). **What stays on the phone:** the weather, the radar pictures, My location, widgets, warnings already told, which place is showing.

## 11. Crates

These are candidates. Test each on the Pixel 9a, run `cargo deny`, credit each in About and the README, and name them in the outline. Use Plenty Core's own pieces first wherever it has one (rule 9).

| Job | Crate | Licence | Notes |
|---|---|---|---|
| HTTPS requests | `ureq` 3 with `rustls`, through Plenty Core's network piece | MIT or Apache-2.0 | Needs the total time limit and IPv6/IPv4 racing in §8. Check `ureq` does both; if not, Core's network piece adds them (§12). |
| JSON | `serde`, `serde_json` | MIT or Apache-2.0 | Already in Plenty Core. |
| Time zones and dates | `jiff` (with its bundled time zone data) | MIT or Unlicense | Each place's own zone; BOM's UTC midnights. Pure Rust. |
| Radar pictures (PNG) | `png` | MIT or Apache-2.0 | Decode BOM's indexed-colour PNGs and their transparency layers; put the layers together once per view. Pure Rust. |
| BOM's FTP | our own code | — | Declan's choice (§2). Plain TCP from Rust's standard library, passive mode. |
| Geohash, map links, moon phase, warning HTML to words | our own code | — | Small and specific. |
| Map tiles (Pick on a map) | Plenty Core's map piece (§12) on Core's HTTP and `png` | — | Raster tiles only. |

## 12. For Plenty Core and the Plenty Connect chat

**Plenty Core first** (Standard §17 rule 9: other apps need them too), under Declan's standing go for Core gaps:

1. **`plenty-ui` picker as a list:** Calculator's `ModePicker` has tiles; Your places needs rows (icon, name, a line, a value on the right, the chosen one outlined with a tick), a search bar that can offer results to add, an "Add" section and a footer link. Warranty, Budget and Talk will want the same.
2. **`plenty-ui` charts:** a line with bars under it, scrolling sideways with a day marker (Hourly); a low-to-high range bar on a shared scale (Week, Today); a thin meter (tiles); next-hour bars. Spoken summaries. Budget's Insights and Plants need charts too.
3. **`plenty-ui` zoomable layered picture:** layers drawn together, pinch up to 5×, drag, double-tap to fit, a marker at a point, frames played back on a timeline with Play/Pause. Gallery and Warranty's viewer can share the zoom.
4. **`plenty-ui` map point picker:** OpenStreetMap raster tiles through Core's HTTP and cache, drag and pinch, tap to drop a pin, the attribution always on, a bottom card with an action. Plants and Find will need it.
5. **`plenty-ui` warning card:** three levels (severe, watch, information) in all three themes, with an icon and a word, passing contrast.
6. **`plenty-ui` `SettingsPage` header card:** add the page's icon on an app-colour tile, as the Standard §8 and layout sheet page 5 draw it (today's piece shows only the name and line; Calculator shipped without it). Every app gets it.
7. **`plenty-ui` `TopBar` content:** room under the title for an app's own lines (Weather's "My location · 1 of 3", the big temperature, the place dots), keeping the title, ⏷ and cog as they are.
8. **`plenty-ui` `FirstOpen` one screen with Join Plenty Connect:** a third, outlined button with the one-colour Plenty Connect logo (layout sheet page 7), for apps that have Plenty Connect but nothing else to set up.
9. **Network:** a hard limit on each request's whole time, and IPv6/IPv4 tried side by side (§8).
10. **Shell:**
   - **rough location** (once, while the app is open; a recent position straight away; every source at once; whether location is on; open Android's location page)
   - **notification buttons** that open the app at a tab and place
   - a channel that may sound through Do Not Disturb, with checking and opening notification policy access
   - the **widget setup screen** (`APPWIDGET_CONFIGURE`) and asking the home screen to place a widget
   - **see-through** widget backgrounds in `WidgetView`
   - **incoming `geo:` and shared text** handed to Rust
   - the **"today" provider** (§9) as a signature-guarded door, read the same by Kotlin and Rust apps
   - a tile that opens a tab
11. **Background work** at 15 minutes to 3 hours with a network (warnings, rain, widgets), already in `PlentyWorker`: check the intervals.

**For the Plenty Connect chat** (it owns the Standard, the layout sheet and the listings):

1. Standard §5.1 and layout sheet page 2: Weather's main-screen title is the **place's name** with ⏷ (Declan, 14 December 2026), an exception like Calculator's title switch.
2. Layout sheet page 2: it draws the chosen tab's pill as a light tint of the bar, but every app and `plenty-ui` fill it with the accent. Redraw the sheet to match (the accent pill is a thing you press, not the bar).
3. Standard §19.6: note Declan's exception for Plenty Weather (four new parts in the rewrite release).
4. Standard §17, "The shell": add **rough location** and the **"today" door between Plenty apps** to the allowed list (system services Rust can't reach).
5. `apps.py` and the website listing: "rain in the next **hour**" (not two hours); at release add Your places from the title, notification buttons, shortcuts and the Radar tile, Backups, and Widget style.
6. Layout sheet page 5: Widget style's choices (Match the app, Light, Dark) and that an app may also offer a per-widget background with "Follow Widget style" first.
7. The icon set (Plenty Core's open question): Weather's three redrawn row icons (§5.13), so a later family icon set keeps them apart from Your data and Format.
8. No server change: the `weather` collection and its records stay as they are.

## 13. Order of work

1. **Outline** to Declan (crates, order, time); wait for go.
2. **Plenty Core gaps** in §12 first, each with tests, in a new Plenty Core release.
3. **The engine:**
   - BOM and Open-Meteo readers with saved answers as test vectors (today's `WeatherTest` cases as a guide)
   - putting the sources together, units, words
   - the map-link reader (every form in §5.10), geohash, moon
   - our own FTP and the radar picture maths against `bom_radars.tsv`
4. **Places:** the list, adding (every way), My location, the bin, share.
5. **The main screen:** top bar, Today, Hourly (24 hours first), Week, Alerts, swipe, pull to refresh, loading states.
6. **Radar.**
7. **Settings,** every page in §7, and Connection check.
8. **Background:** warnings, rain soon, daily forecast, the four channels.
9. **Data:** the takeover (§9), sync records, Weather's file both ways, the settings file, Backups, Transfer, phone and folder sync.
10. **Shell:** widgets with setup, the today provider, intents.
11. **Check against the inventory (§10)** with every check green, before any new part.
12. **The new parts** (§6): Your places from the title, the 48-hour chart, notification buttons, shortcuts and tile.
13. **Release 0.21.0 (beta)** when every check passes. Release note: "Rewritten in Rust on Plenty Core. Everything is where it was, plus: tap the place's name to switch places, a 48-hour chart, buttons on warning and rain notifications, shortcuts and a Quick Settings tile for the radar, and scheduled backups." Then the wrap-up, STATUS and the card.

## 14. Checks

- **Unit tests:**
  - every reader against saved BOM and Open-Meteo answers
  - putting sources together when one or more fail
  - map links (every app's form, short links needing a look-up)
  - units
  - the radar picture corners
  - the FTP replies (multi-line, 450/550, time-outs, too big)
  - the takeover
  - Weather's file both ways
  - the settings rules (protected `om_mode`; this-phone keys never leave)
  - the today provider's row
- **Build, screens** (all six: phone, small phone, tablet, sideways, large text, dim dark), with an **Australian region** so the shots show °C and km/h. Read every screenshot: this is a first release on Plenty Core.
- **Household check,** debug and release: an old phone's places and settings come back; a work phone's stay its own; a Kotlin 0.20.4 phone and the Rust phone sync the same two records both ways.
- **Takeover test:**
  1. Install 0.20.4.
  2. Add three places (one My location), pick a radar for one and 256 km, change sources, units, tiles and notifications, set an Open-Meteo key, place two widgets (one See-through), remove a place to the bin, join a test server.
  3. Update to the new app.
  4. Check that everything is there, the widgets keep showing, the key still works and isn't in any export, nothing is resent, no warning is told twice, and Plenty Clock (0.20.x) still reads today's forecast.
- **First-load speed:** on the Pixel 9a over Wi-Fi and mobile data, the first weather shows within a few seconds of adding a place; with IPv6 broken on the network it still does.
- **Accessibility:**
  - every icon, dot, chip, tile and radar control spoken
  - 48dp targets
  - contrast: the warning card levels and the accent text pass 4.5:1 in all three themes
  - the largest text with nothing cut off (the top bar's big temperature included)
  - No swiping turns place-swiping off

## 15. Still open

- **"Phone" or "device"** in pairing and Transfer steps ("Pair a phone", "Waiting for the other phone…"): Plenty Core's open question for every app, not Weather's.
- **The rest of Plenty Core's icon set** (back, more, search…): stand-ins until a design chat draws them. Weather's own icons (the five tabs, the weather pictures, radar, the Settings rows) are drawn in the mock-ups as a guide.
- **A widget showing warnings**, lightning, or pollen outside Europe: not asked for; hold any idea for Declan's go.

## 16. Pictures and where the files go

**Declan puts these in the inbox:**
- This handover → `/srv/plenty-inbox/4-Apps/Weather/Handovers/`
- The pictures and the three icon files → `/srv/plenty-inbox/4-Apps/Weather/Designs/` (replacing the 1.0.0 pictures of the same names)

Then Claude Code moves `20261212 Plenty Weather rewrite handover 1.1.0.md` to `/srv/plenty-inbox/9-Old/`, updates the card (`4-Apps/Weather/README.md`) and adds a line to `Inbox-log.md`.

**The pictures** (390 px wide at 2×, true black theme):

| Picture | Shows |
|---|---|
| `20261214 Plenty Weather Today.png` | Today, the whole page, with a warning card in the new style (§5.3) |
| `20261214 Plenty Weather Hourly.png` | The 48-hour chart and the list (§5.4, §6.4) |
| `20261214 Plenty Weather Week.png` | Week with today open (§5.5) |
| `20261214 Plenty Weather Radar.png` | Radar with the range chips under the picture (§5.6) |
| `20261214 Plenty Weather Alerts.png` | Two warnings, one open (§5.7) |
| `20261214 Plenty Weather First open.png` | First open, one screen (§5.8) |
| `20261214 Plenty Weather No places yet.png` | The empty screen (§5.2) |
| `20261214 Plenty Weather Your places.png` | The new place picker (§6.1) |
| `20261214 Plenty Weather Settings Places.png` | Settings › Places with the ⋮ menu (§5.9) |
| `20261214 Plenty Weather Pick on a map.png` | The map picker with OSM's credit (§6.5) |
| `20261214 Plenty Weather Settings main page.png` | The main page in its fixed order (§7.1) |
| `20261214 Plenty Weather Settings Weather sources.png` | A sub-page: header card, values, ⓘ (§7.2) |
| `20261214 Plenty Weather Settings Notifications.png` | Notifications (§7.3) |
| `20261214 Plenty Weather Settings Make it yours.png` | Widgets at the top, Widget style, the tile row (§7.4) |
| `20261214 Plenty Weather Settings Weather widgets.png` | The widgets page (§7.6) |
| `20261214 Plenty Weather Set up the widget.png` | A widget's setup with Follow Widget style (§7.6) |
| `20261214 Plenty Weather Home screen.png` | Both widget looks, the shortcuts, the Radar tile, the notifications with buttons (§6.2, §6.3) |
| `Plenty Weather icon Weather sources.svg`, `Plenty Weather icon Weather units.svg`, `Plenty Weather icon Connection check.svg` | The three redrawn row icons (§5.13) |

The live design canvas these came from is Declan's, in Claude ("Plenty Weather design").
