<p align="center">
  <img src="docs/icon.svg" width="112" alt="Plenty Weather icon">
</p>

<h1 align="center">Plenty Weather</h1>

<p align="center">
  <strong>Forecasts, radar and warnings from the BOM.</strong><br>
  Free and open source, for Android. Private by design: no account, no ads, no tracking.
</p>

<p align="center">
  <a href="https://github.com/plentysoftware/plenty-weather/releases"><img alt="Beta version" src="https://img.shields.io/github/v/release/plentysoftware/plenty-weather?include_prereleases&label=beta&color=ffcd00"></a>
  <img alt="Android 8.0 or newer" src="https://img.shields.io/badge/Android-8.0%2B-0B6E4F">
  <img alt="Licence: GPL-3.0" src="https://img.shields.io/badge/licence-GPL--3.0-0F1F3A">
  <img alt="No account, no ads, no tracking" src="https://img.shields.io/badge/no%20account%20·%20no%20ads%20·%20no%20tracking-grey">
</p>

<p align="center">
  <a href="https://github.com/plentysoftware/plenty-weather/releases/latest"><img alt="Download the APK from GitHub" src="docs/badge-download-apk.svg" height="54"></a>
  <a href="https://plentysoftware.org/apps/weather/#install"><img alt="Get it on F-Droid from the Plenty Apps repo" src="docs/badge-fdroid.svg" height="54"></a>
  <a href="https://apps.obtainium.imranr.dev/redirect?r=obtainium://add/https://github.com/plentysoftware/plenty-weather"><img alt="Get it on Obtainium" src="https://raw.githubusercontent.com/ImranR98/Obtainium/main/assets/graphics/badge_obtainium.png" height="62"></a>
</p>

<p align="center">
  <a href="#install">Get it</a> ·
  <a href="#what-it-does">What it does</a> ·
  <a href="#help">Help</a> ·
  <a href="#privacy">Privacy</a> ·
  <a href="SECURITY.md">Security</a> ·
  <a href="https://plentysoftware.org/apps/weather/">Website</a> ·
  <a href="#part-of-plenty-apps">All Plenty apps</a>
</p>


<p align="center">
  <img src="https://plentysoftware.org/apps/weather/shots/1.webp" width="200" alt="Plenty Weather: Today, with the warnings at the top">
  <img src="https://plentysoftware.org/apps/weather/shots/2.webp" width="200" alt="Plenty Weather: Hourly, the next two days">
  <img src="https://plentysoftware.org/apps/weather/shots/3.webp" width="200" alt="Plenty Weather: Week, every day with its rain and UV">
  <img src="https://plentysoftware.org/apps/weather/shots/4.webp" width="200" alt="Plenty Weather: live radar from the Bureau of Meteorology, Townsville">
</p>

Plenty Weather puts the Bureau of Meteorology's forecasts, live radar and warnings in one private app, with Open-Meteo filling in the rest and covering everywhere outside Australia. No account, no ads and no tracking: your places stay on your phone. Rebuilt in Rust from 0.21.0.

> **Beta.** Plenty Weather is in beta (versions 0.x; the badge above shows the newest). It works and people use it every day, but expect the odd rough edge, and back up anything important. Releases are marked "(beta)".

## What it does

- **Today**: One long page: the next hours, rain in the next two hours, the week ahead, and tiles for wind, rain, air quality, humidity, UV, visibility, pressure, sunrise and sunset, the moon and more.
- **Hourly and week**: A chart of the next two days, and every day of the week with its rain, wind, UV and fire danger.
- **Live radar from BOM**: The Bureau's own radar pictures from the radar nearest you (or any radar you pick), at 64, 128, 256 or 512 km, on BOM's own map with towns and range rings, played back over the last hour. Pinch to zoom.
- **Warnings**: Storm, cyclone, flood, fire and heat warnings for your places, with a notification when one is issued, and urgent ones able to come through Do Not Disturb.
- **Your places**: Where you are, a search, a point on the map, a place shared from Plenty Maps or any map app (Google Maps, Apple Maps, OpenStreetMap, Waze, HERE, Bing, OsmAnd, Organic Maps, CoMaps), or coordinates. Swipe between them. Places outside Australia are named by OpenStreetMap if you allow it, or by their coordinates.
- **Share a place**: give one of your places to anyone, as a QR code their camera reads, or by Bluetooth, a message or another app. Nothing goes through a server.
- **Your choice of source**: The Bureau first in Australia, then Open-Meteo: the free service, your own key, or your own Open-Meteo server. Pick the forecast model too.
- **Widgets**: Each widget shows the place you pick, now only or with the next five days, on the app colour, dark, light or see-through, and keeps itself up to date.
- **Today's forecast for your other Plenty apps**: Plenty Clock can read today's forecast for your first place aloud when you stop a morning alarm. Only Plenty apps can read it, and you can turn it off.
- **Like the family**: The same look, settings (in the same order), recycle bin and Export everything as the other Plenty apps, a Permissions page that shows what Weather may use, and a connection check that shows which weather service is slow or out. Temperature, rain and distance units come from Format, like every Plenty app.
- **Plenty Connect**: your places and settings (never the weather itself) synced and backed up with your household's own server, over an encrypted link, so a new phone gets them back. Scan its QR code once and every Plenty app on the phone can join; an app installed later says Welcome back and joins with a tap. Syncs every 15 minutes (or as often as you pick) and a few seconds after you change something.
- **Sync without a server**: sync through a folder you pick (a USB stick, Syncthing, a cloud folder), locked with a password. (Pairing two phones over your Wi-Fi is coming back in a later version.)
- **Your data**: choose what to export or import, with a tick box for each part (your settings too), or move everything to a new phone by QR code over Wi-Fi.
- **Make it yours** and **Accessibility**: its own colours or the Plenty Apps family colours, any colour from a wheel, corners, spacing, date format, light, dark or true black, text size, contrast and more.
- **Privacy and security**: App lock (fingerprint, PIN or pattern), Hide from screenshots, and whether other Plenty apps may read today's forecast.
- **For tinkerers**: save your settings as a readable JSON file (Settings › Your data), bring them into another phone, and see exactly what the app stores.
- **Send feedback**: email Plenty Software (no account needed) or report it on GitHub; the app and phone details go in only if you tick them.


> Forecasts, radar and warnings come straight to your phone from the Bureau of Meteorology and Open-Meteo, for your own personal use. Lightning, satellite pictures and pollen outside Europe need paid services, so they aren't here.

## Install

| | |
|---|---|
| **F-Droid** (recommended) | Add the Plenty Apps repo: on your phone, open [https://plentysoftware.org/apps/weather/](https://plentysoftware.org/apps/weather/) and tap **Add the Plenty Apps repo**, or in F-Droid go to Settings → Repositories → + and paste the link below. Then search for Plenty Weather. |
| **Obtainium** | [Add Plenty Weather to Obtainium](https://apps.obtainium.imranr.dev/redirect?r=obtainium://add/https://github.com/plentysoftware/plenty-weather), or add `https://github.com/plentysoftware/plenty-weather`. |
| **APK** | Download it from [Releases](https://github.com/plentysoftware/plenty-weather/releases/latest). |

```
https://apps.plentysoftware.org/repo?fingerprint=DA44D65827E471D60B6237021C0DF362D208F990466E1C71A360FDCD469E2A87
```

Every Plenty app is signed with the same key, so all three give you exactly the same app. To check you have the
real thing (SHA-256):

- App signing certificate: `1A:5E:1A:45:D5:A3:11:F2:80:6E:65:D2:73:CE:D9:68:AE:A7:37:F7:D7:0C:9C:5C:8E:B4:BF:E6:2A:45:D8:3B`
- F-Droid repo key: `DA:44:D6:58:27:E4:71:D6:0B:62:37:02:1C:0D:F3:62:D2:08:F9:90:46:6E:1C:71:A3:60:FD:CD:46:9E:2A:87`

## Help

### Plenty Weather

<details>
<summary><b>The weather takes a long time to load, or doesn't load</b></summary>

Weather asks every service at the same time and shows each part as it arrives, so the first weather usually shows within a few seconds. If it doesn't, open **Settings › Connection check**: it asks each service (BOM's forecasts, Open-Meteo, BOM's radar pictures) and shows how long each took and what went wrong, in plain words. Tap **Copy results** and send them with **Send feedback** if you'd like us to look.

</details>

<details>
<summary><b>Where does the radar come from? Why does it look like BOM's old radar?</b></summary>

It's BOM's own radar pictures, the ones BOM publishes for everyone: each radar's 64, 128, 256 and 512 km views, a new picture every 5 to 10 minutes, on BOM's own background, towns and range rings. BOM's new website draws its radar with a mapping company's service that needs BOM's private key, so apps like this can't use it. Tap **Change** on the Radar tab to pick another nearby radar.

</details>

<details>
<summary><b>Which map links can I paste or share?</b></summary>

Coordinates (like `-19.26, 146.82` or `19.26 S 146.82 E`), `geo:` links, and links from Google Maps, Apple Maps, OpenStreetMap, Waze, HERE WeGo, Bing Maps, OsmAnd, Organic Maps, CoMaps and Plenty Maps. These are read on your phone. Short links (like `maps.app.goo.gl` or `maps.apple` links) hide the spot, so Weather asks before opening the link once to see where it points.

</details>

<details>
<summary><b>What does Weather keep on Plenty Connect?</b></summary>

Your places (in order) and your settings: Weather's own (sources, wind and pressure units, tiles, notifications, radar range) and the family look (Make it yours, Accessibility, Language and region, Format). Never the weather, your location, your Open-Meteo key or your own server's address. Only you can see them. It needs a Plenty Connect server that keeps Weather's places (0.20.0 or newer): if yours is older, Settings › Plenty Connect says it needs an update, and everything stays on your phone until then.

A sync folder (**Settings › Plenty Connect › Other ways to sync**) keeps the same places and settings in step between your phones, with or without a server. (Pairing two phones over your Wi-Fi is coming back in a later version.)

</details>

<details>
<summary><b>How do I set up a widget?</b></summary>

**Settings › Make it yours › Widgets › Add a widget**, or touch and hold your home screen, tap **Widgets** and find Weather. Pick its place, look and background as it's added; change them later in **Settings › Make it yours › Widgets**. Widgets update themselves every hour by default.

</details>

<details>
<summary><b>Where do I change °C or °F, millimetres or inches?</b></summary>

In **Settings › Format**, the same in every Plenty app: **Temperature** for °C or °F, and **Units** for millimetres and kilometres or inches and miles. Each starts from your region (Settings › Language and region). Wind (km/h, m/s, knots, mph or Beaufort) and pressure (hPa, inHg or mmHg) are in **Settings › Weather units**.

</details>

<details>
<summary><b>Can other apps see my weather?</b></summary>

Only other Plenty apps on your phone, and only today's forecast for your first place (where it is by name, the temperature, high, low, chance of rain, a few words and any BOM warning). Plenty Clock uses it to read the forecast when you stop a morning alarm. Android only lets apps signed with the Plenty Apps key read it, nothing is fetched for them, and nothing leaves your phone. Turn it off in **Settings › Privacy and security › Share today's forecast**.

</details>

<details>
<summary><b>How do I give a place to someone?</b></summary>

In **Places**, tap **⋮** next to the place, then **Share with someone**. Their phone's camera reads the QR code and opens the spot in a map app or in Plenty Weather; **Send another way** sends it by Bluetooth, a message or another app. The weather itself isn't sent: their phone asks for it.

</details>

### Every Plenty app

The same in every app, so you only learn it once. Also on [the help page](https://plentysoftware.org/apps/help/).

**Getting started**

<details>
<summary><b>Is it really free? What's the catch?</b></summary>

There isn't one. Every Plenty app is free and open source (GPL-3.0): no ads, no account, no analytics, no tracking and nothing to pay for. The code is all on GitHub for anyone to read and check.

</details>

<details>
<summary><b>Do I need a server or an account?</b></summary>

No. Every app works fully on its own phone, offline. **Plenty Connect** is an optional server you can run at home so your phones and your household stay in step and backed up. Two phones of your own can also stay in step with no server at all (**Settings › Plenty Connect › Other ways to sync**). Nobody needs an account anywhere.

</details>

<details>
<summary><b>Which Android do I need?</b></summary>

Android 8 or newer, on any phone or tablet. No Google Play services needed, so they run on GrapheneOS, CalyxOS, /e/OS and LineageOS too.

</details>

<details>
<summary><b>How do I get updates?</b></summary>

If you installed from the [Plenty F-Droid repo](https://plentysoftware.org/apps/#install), F-Droid updates them for you. If you installed by hand from GitHub, download the newest APK from the app's releases and open it: it installs over the old one and keeps everything.

</details>

<details>
<summary><b>Why is it called "beta"?</b></summary>

Versions starting with 0 (like 0.20.0) are beta releases: they work, and people use them every day, but expect the odd rough edge and keep a backup of anything important. Version 1.0 means the app is finished and checked on real phones.

</details>

<details>
<summary><b>Android says the app is from an unknown source, or blocks a setting</b></summary>

That's normal for apps not from the Play Store. Allow your app store (or browser) to install apps when Android asks. On Android 13 and newer, some settings (like being the default phone app, or reading notifications) are blocked for side-loaded apps until you allow them: open **Settings › Apps ›** the app, tap the three dots at the top right, then **Allow restricted settings**, and confirm with your screen lock.

</details>

<details>
<summary><b>I had the apps before December 2026, and now there are two of each</b></summary>

The apps moved to Plenty Software, so each one has a new app ID (`org.plentysoftware.…`; it was `family.plenty.…`) and Android treats it as a new app. Install the new one, bring your things across (join Plenty Connect again, or **Move your data** in the old app and bring it in on the new one), check everything is there, then uninstall the old one. If you used the F-Droid repo, remove the old repo and add the new one: the fingerprint is the same.

</details>

**Your data**

<details>
<summary><b>Where is my data kept? Is any of it sent anywhere?</b></summary>

On your phone. It only leaves when you send it: to your own Plenty Connect server, your other phone if you pair them, an account you added (like Nextcloud or Jellyfin), or a person you share with. There is no analytics, crash reporting or advertising ID in any Plenty app.

</details>

<details>
<summary><b>How do I back up?</b></summary>

Open **Settings › Your data › Choose what to export**: tick what goes in (your data, your settings, your Plenty Connect details) and save one file, locked with a password if you like. Keep it somewhere safe, like a USB stick or a cloud folder. **Settings › Backups** makes automatic backups to a folder you pick. With Plenty Connect, your things are on your server too, and the server backs itself up every night.

</details>

<details>
<summary><b>How do I move to a new phone?</b></summary>

**With Plenty Connect:** install the apps on the new phone and join (scan the QR code in the Plenty Connect app and tap **Join all my apps**, or answer **Use Plenty Connect?** when an app starts for the first time). Everything of yours comes straight down.

**Without a server:** on the old phone, open **Settings › Your data › Move to a new phone**, and follow the steps on both phones. Both phones need the same Wi-Fi (or one phone's hotspot). It's encrypted and goes straight from phone to phone. Or save a file with **Choose what to export** on the old phone and bring it in with **Choose what to import** on the new one.

</details>

<details>
<summary><b>Can my two phones stay the same without a server?</b></summary>

Yes. In **Settings › Plenty Connect › Other ways to sync**, choose **Sync with your other phone** on both phones and scan the code one shows with the other (check both show the same six numbers). After that they stay in step whenever they're on the same Wi-Fi, encrypted from phone to phone. The last change wins, and something deleted on one phone goes to the other's recycle bin. **Sync through a folder** does the same through a folder both phones can see (a USB stick, Syncthing, a cloud folder), locked with a password. Each app's page says what it keeps in step.

</details>

<details>
<summary><b>Does bringing something in replace what I have?</b></summary>

No. Bringing things in always adds: anything with the same name is kept twice rather than written over, and nothing you have is removed. With **Choose what to import**, you tick exactly what comes back.

</details>

<details>
<summary><b>I deleted something by mistake</b></summary>

Look in **Settings › Recycle bin** (some apps have it in their menu too): deleted things wait there for 30 days. With Plenty Connect, an admin can also put back anything deleted in the last 30 days from **Recently deleted** on the server's web page or in the Plenty Connect app, and it comes back on every phone it was on.

</details>

<details>
<summary><b>What does the backup password do? I forgot it.</b></summary>

It locks every automatic backup (in **Settings › Backups**), so a copied backup is no use to anyone else. It's kept sealed by your phone's secure hardware. If you forget it, backups made with it can't be opened: nobody (us included) can get it back. Set a new one and make a fresh backup straight away.

</details>

**Plenty Connect (optional)**

<details>
<summary><b>How do I join my household's server?</b></summary>

Easiest: install the **Plenty Connect** app, scan the QR code from the server's web page (**Add a device**), then tap **Join all my apps**. Every Plenty app on the phone joins as you. Apps installed later ask **Use Plenty Connect?** when they start, or say **Welcome back**: one tap and they're in. You can also join one app on its own from its **Settings › Plenty Connect › Scan the QR code**.

</details>

<details>
<summary><b>How do I share something with my family?</b></summary>

Join Plenty Connect first. Then open the list, calendar, note, card or recipe and tap **Share** (**Who sees it**), and choose **Shared with family**: **Everyone in the household** or the people you pick, each able to edit or view only. (**On your account** keeps it to yourself on all your phones; **This phone only** keeps it off the server altogether.) You stay the owner: only you can change who it's shared with, or delete it. Taking a share away takes it off their phones. Without a server, **Share with someone** sends one thing to a phone nearby with a QR code, or through any app.

</details>

<details>
<summary><b>Something shared with me says "View only"</b></summary>

Whoever shared it chose view only. Ask them to change you to **Can edit**.

</details>

<details>
<summary><b>How do I stop syncing, or leave the server?</b></summary>

In the app's **Settings › Plenty Connect**: **Disconnect this app** stops only that app (your data stays on the server). **Leave the server** takes you off on every phone: choose to keep your data on the server, or have it deleted in 30 days. What's on your phones stays on your phones either way.

</details>

<details>
<summary><b>An app asks me to join again</b></summary>

From version 0.20.0 the link between phone and server must be encrypted, and phones that joined before Plenty Connect 0.2.0 can't do that. Scan a new code (the server's **Add a device**, or **Join all my apps** in the Plenty Connect app) and everything carries on: nothing on the phone or the server is lost.

</details>

<details>
<summary><b>Is it safe? Who can see my things on the server?</b></summary>

Only you, and the people you share with. The link between phone and server is encrypted (even at home), the data is encrypted on the server's disk, and each app signs every request with its own key. Admins run the server, but each person has their own space.

</details>

<details>
<summary><b>Where do I find the full guide?</b></summary>

The [Plenty Connect guide](https://github.com/plentysoftware/plenty-connect/blob/main/docs/guide.md) covers setting the server up, people and admins, passphrases, phones, sharing, backups, updates, Home Assistant and getting to it away from home.

</details>

**Settings and privacy**

<details>
<summary><b>Every app's settings are in the same order</b></summary>

On purpose: **Plenty Connect** (with **Other ways to sync**), **Your data**, **Backups** and the **Recycle bin**, then the app's own settings, **Notifications**, **Permissions**, **Make it yours**, **Accessibility**, **Language and region**, **Format**, **Privacy and security**, and **Help**, **Send feedback** and **About**. An app with real technical settings has **Advanced** just before Help; rows an app has nothing for aren't there (Plenty Calculator has no Plenty Connect). **Search settings** at the top finds any setting.

</details>

<details>
<summary><b>How do I lock the app?</b></summary>

Open **Settings › Privacy and security › App lock** and choose fingerprint or face, a PIN or a pattern, and how long it stays unlocked after you leave it. The PIN and pattern are kept on the phone as a salted hash. Turn on **Hide from screenshots** there too: it also blanks the app's preview in your recent apps.

</details>

<details>
<summary><b>What does the Permissions page show?</b></summary>

**Settings › Permissions** lists every permission the app uses, what it's for in plain words and whether it's allowed. Tap one to allow it, or to open Android's page for it. **App permissions** at the bottom opens all of them in Android's settings.

</details>

<details>
<summary><b>Where are units, dates and the 12 or 24-hour clock?</b></summary>

**Settings › Format**: units and measurements, currency, how dates are written, 12 or 24-hour time and the first day of the week. Each starts from your region (**Settings › Language and region**), and you can change any of them. They're the same setting in every Plenty app.

</details>

<details>
<summary><b>Can I copy my look and settings to another app or phone?</b></summary>

Yes: **Settings › Your data › Choose what to export**, tick only **Settings**, then bring the file in on the other phone with **Choose what to import**. It holds settings only (colours, layout, accessibility), never your data or anything secret. **Reset all settings** (**Your data › On this phone**) puts every setting back without touching your data or app lock.

</details>

<details>
<summary><b>Reminders or notifications come late, or not at all</b></summary>

Some phones close apps in the background to save battery. In the app's **Settings › Permissions**, allow notifications and **Alarms and reminders** if it lists them, and set battery use to **Unrestricted**. [dontkillmyapp.com](https://dontkillmyapp.com/) has steps for each phone brand.

</details>

**Problems and ideas**

<details>
<summary><b>The app closed unexpectedly</b></summary>

Sorry about that. The next time you open it, it says so and offers **Copy details**. Those details stay on your phone: nothing is sent anywhere. Paste them into **Settings › Send feedback** (email Plenty Software, or report it on GitHub) and we'll fix it.

</details>

<details>
<summary><b>How do I report a problem or suggest something?</b></summary>

**Settings › Send feedback**: **Email Plenty Software** (no account needed; tick the box to add the app and Android versions and the phone's model, and it shows exactly what goes in), or **Report on GitHub** (needs a GitHub account; everyone can see it). Or email [support@plentysoftware.org](mailto:support@plentysoftware.org) yourself. Security problems: please follow the app's **SECURITY.md** instead of a public issue.

</details>

<details>
<summary><b>Can I help?</b></summary>

Yes: report bugs, suggest ideas, or send a pull request. Every app builds with Android Studio from its GitHub repo (see **Build** on its page).

</details>

Still stuck? [Open an issue](https://github.com/plentysoftware/plenty-weather/issues/new) or email [support@plentysoftware.org](mailto:support@plentysoftware.org).

## Build

Plenty Weather is written in Rust on [Plenty Core](https://github.com/plentysoftware/plenty-core) (its screens in
[Slint](https://slint.dev)). GitHub Actions builds every APK (`.github/workflows/build.yml`); to build one yourself:

```
git clone --recurse-submodules https://github.com/plentysoftware/plenty-weather
cd plenty-weather
cargo test --workspace
(cd crates/app && cargo ndk --platform 26 -t arm64-v8a -o jniLibs build --release)
./gradlew -p android assembleDebug
```

## Credits

Built on [Bureau of Meteorology](https://www.bom.gov.au/), [Open-Meteo](https://open-meteo.com/), [Socket Weather (how the BOM data is read)](https://github.com/chris-horner/SocketWeather) and [OpenStreetMap contributors (the map, and names through Nominatim)](https://www.openstreetmap.org/copyright). Thank you to everyone who made them.

| Also uses | Licence |
|---|---|
| [Plenty Core](https://github.com/plentysoftware/plenty-core) | GPL-3.0 |
| [Slint](https://slint.dev/) | GPL-3.0 |

And the libraries in every Plenty app (Android Jetpack, Material Components, Glide, ZXing and more): [every one, with its licence](https://plentysoftware.org/apps/credits/).

## Privacy

No ads, no account, no analytics, no tracking. Your data stays on your phone, on your own Plenty Connect server if you join one (only you can see Weather's records there), and in a sync folder if you pick one.

Weather asks the Bureau of Meteorology and Open-Meteo about the places you add, straight from your phone: only the place is sent, nothing about you. BOM's radar pictures come from BOM's public radar server, which only offers them unencrypted (only which radar is asked for). A short map link (like `maps.app.goo.gl`) is only opened after you say yes. Picking a place on a map loads OpenStreetMap's map pictures, only while it's open. A point you add outside Australia is named by OpenStreetMap's Nominatim (sent the point, once); turn OpenStreetMap off in Going online and it's named by its coordinates instead. Other Plenty apps on your phone can read today's forecast for your first place, unless you turn that off.

## Part of Plenty Apps

<p align="center"><a href="https://plentysoftware.org/apps/"><img src="https://plentysoftware.org/apps/brand/plenty-apps-logo.svg" width="300" alt="Plenty Apps"></a></p>

<p align="center">A family of free, open-source, local-first Android apps. Private by design, open for anyone to
check, and built to keep working for years without anyone's cloud.</p>

<p align="center"><a href="https://plentysoftware.org/apps/talk/"><img src="https://plentysoftware.org/apps/brand/icons/talk.svg" width="52" alt="Plenty Talk" title="Plenty Talk"></a> <a href="https://plentysoftware.org/apps/phone/"><img src="https://plentysoftware.org/apps/brand/icons/phone.svg" width="52" alt="Plenty Phone" title="Plenty Phone"></a> <a href="https://plentysoftware.org/apps/messages/"><img src="https://plentysoftware.org/apps/brand/icons/messages.svg" width="52" alt="Plenty Messages" title="Plenty Messages"></a> <a href="https://plentysoftware.org/apps/contacts/"><img src="https://plentysoftware.org/apps/brand/icons/contacts.svg" width="52" alt="Plenty Contacts" title="Plenty Contacts"></a> <a href="https://plentysoftware.org/apps/calendar/"><img src="https://plentysoftware.org/apps/brand/icons/calendar.svg" width="52" alt="Plenty Calendar" title="Plenty Calendar"></a> <a href="https://plentysoftware.org/apps/notes/"><img src="https://plentysoftware.org/apps/brand/icons/notes.svg" width="52" alt="Plenty Notes" title="Plenty Notes"></a> <a href="https://plentysoftware.org/apps/to-do/"><img src="https://plentysoftware.org/apps/brand/icons/to-do.svg" width="52" alt="Plenty To Do" title="Plenty To Do"></a> <a href="https://plentysoftware.org/apps/clock/"><img src="https://plentysoftware.org/apps/brand/icons/clock.svg" width="52" alt="Plenty Clock" title="Plenty Clock"></a> <a href="https://plentysoftware.org/apps/calculator/"><img src="https://plentysoftware.org/apps/brand/icons/calculator.svg" width="52" alt="Plenty Calculator" title="Plenty Calculator"></a> <a href="https://plentysoftware.org/apps/voice-recorder/"><img src="https://plentysoftware.org/apps/brand/icons/voice-recorder.svg" width="52" alt="Plenty Voice Recorder" title="Plenty Voice Recorder"></a> <a href="https://plentysoftware.org/apps/wallet/"><img src="https://plentysoftware.org/apps/brand/icons/wallet.svg" width="52" alt="Plenty Wallet" title="Plenty Wallet"></a> <a href="https://plentysoftware.org/apps/music/"><img src="https://plentysoftware.org/apps/brand/icons/music.svg" width="52" alt="Plenty Music" title="Plenty Music"></a> <a href="https://plentysoftware.org/apps/recipes/"><img src="https://plentysoftware.org/apps/brand/icons/recipes.svg" width="52" alt="Plenty Recipes" title="Plenty Recipes"></a> <a href="https://plentysoftware.org/apps/files/"><img src="https://plentysoftware.org/apps/brand/icons/files.svg" width="52" alt="Plenty Files" title="Plenty Files"></a> <a href="https://plentysoftware.org/apps/warranty/"><img src="https://plentysoftware.org/apps/brand/icons/warranty.svg" width="52" alt="Plenty Warranty" title="Plenty Warranty"></a> <a href="https://plentysoftware.org/apps/gallery/"><img src="https://plentysoftware.org/apps/brand/icons/gallery.svg" width="52" alt="Plenty Gallery" title="Plenty Gallery"></a> <a href="https://plentysoftware.org/apps/mail/"><img src="https://plentysoftware.org/apps/brand/icons/mail.svg" width="52" alt="Plenty Mail" title="Plenty Mail"></a> <a href="https://plentysoftware.org/apps/maps/"><img src="https://plentysoftware.org/apps/brand/icons/maps.svg" width="52" alt="Plenty Maps" title="Plenty Maps"></a> <a href="https://plentysoftware.org/apps/plants/"><img src="https://plentysoftware.org/apps/brand/icons/plants.svg" width="52" alt="Plenty Plants" title="Plenty Plants"></a> <a href="https://plentysoftware.org/apps/camera/"><img src="https://plentysoftware.org/apps/brand/icons/camera.svg" width="52" alt="Plenty Camera" title="Plenty Camera"></a> <a href="https://plentysoftware.org/apps/budget/"><img src="https://plentysoftware.org/apps/brand/icons/budget.svg" width="52" alt="Plenty Budget" title="Plenty Budget"></a> <a href="https://plentysoftware.org/apps/connect/"><img src="https://plentysoftware.org/apps/brand/icons/connect.svg" width="52" alt="Plenty Connect" title="Plenty Connect"></a></p>

<p align="center"><a href="https://plentysoftware.org/apps/">See all the apps</a> · <a href="https://github.com/plentysoftware/plenty-apps">The shared code</a></p>

## Licence

GPL-3.0. See [LICENSE](LICENSE).
