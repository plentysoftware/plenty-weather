#!/usr/bin/env python3
"""
A tour of Weather's own screens, on an Android emulator, with a screenshot of each and a note of any crash:
every tab for each test place, the live BOM radar (64 to 512 km, Change radar, zoom), adding places every way
(search, a pasted link from each map app, a short link's question, Plenty Maps' steps, coordinates), the
connection check, sharing a place, and every settings page and sub-page Weather has (Plenty Connect, Weather
sources, Weather units, Today screen, Widgets under Make it yours and a widget's setup, Notifications, Permissions,
Your data, Privacy and security, About), and that today's forecast and the settings screen are closed to other apps.

BOM's forecast service doesn't answer GitHub's computers, so Bohle Plains carries a saved BOM answer
(tools/screens_seed.sh); Open-Meteo and BOM's radar pictures answer live. Debug build only (it opens screens
straight from adb). Usage: tour.py <apk> <out dir>
"""
import os, re, subprocess, sys, time
import xml.etree.ElementTree as ET

APK, OUT = sys.argv[1], sys.argv[2]
os.makedirs(OUT, exist_ok=True)
PKG = "org.plentysoftware.weather.debug"
A = "org.plentysoftware.weather"
report, problems = [], []
n = [0]


def sh(*a, timeout=60, both=False):
    try:
        r = subprocess.run(a, capture_output=True, text=True, timeout=timeout)
        return r.stdout + r.stderr if both else r.stdout
    except subprocess.TimeoutExpired:
        return ""


def adb(*a, timeout=60, both=False):
    return sh("adb", *a, timeout=timeout, both=both)


def shot(name, wait=1.2):
    n[0] += 1
    f = f"{n[0]:03d}-" + re.sub(r"[^a-z0-9]+", "-", name.lower()).strip("-")[:60] + ".png"
    time.sleep(wait)
    with open(os.path.join(OUT, f), "wb") as out:
        subprocess.run(["adb", "exec-out", "screencap", "-p"], stdout=out, timeout=30)
    report.append(f"![{name}]({f})  \n{name}\n")


def dump():
    adb("shell", "uiautomator", "dump", "/sdcard/ui.xml")
    x = adb("shell", "cat", "/sdcard/ui.xml")
    try:
        return ET.fromstring(x[x.index("<"):])
    except Exception:
        return ET.fromstring("<hierarchy/>")


def label(e):
    return (e.get("text") or e.get("content-desc") or "").strip()


def find(text, exact=False):
    for e in dump().iter("node"):
        t = label(e)
        if (t == text) if exact else (text.lower() in t.lower()):
            return e
    return None


def has(text, exact=False):
    return find(text, exact) is not None


def tap(text, exact=False, scrolls=4, note=True):
    for _ in range(scrolls + 1):
        e = find(text, exact)
        if e is not None:
            b = list(map(int, re.findall(r"\d+", e.get("bounds"))))
            adb("shell", "input", "tap", str((b[0] + b[2]) // 2), str((b[1] + b[3]) // 2))
            time.sleep(1.5)
            return True
        adb("shell", "input", "swipe", "540", "1700", "540", "900", "300")
        time.sleep(0.8)
    if note:
        report.append(f"- couldn't find **{text}**\n")
    return False


def scroll_down():
    adb("shell", "input", "swipe", "540", "1800", "540", "500", "300")
    time.sleep(1)


def crash(where):
    log = adb("logcat", "-b", "crash", "-d")
    if PKG in log or "FATAL EXCEPTION" in log:
        problems.append(f"CRASH at **{where}**\n```\n{log[-3000:]}\n```")
        adb("logcat", "-b", "crash", "-c")
        return True
    return False


def expect(text, where):
    if not has(text):
        problems.append(f"Expected **{text}** on {where}")


def start(activity, *extras, name=None):
    adb("shell", "am", "start", "-W", "-n", f"{PKG}/{A}.{activity}", *extras)
    time.sleep(2.5)
    crash(name or activity)
    shot(name or activity)


def back():
    adb("shell", "input", "keyevent", "4")
    time.sleep(1)


def places():
    """Places opens from the place's name at the top of the main screen (it isn't open to adb)."""
    adb("shell", "am", "start", "-W", "-n", f"{PKG}/{A}.MainActivity")
    time.sleep(2)
    adb("shell", "input", "tap", "300", "260")
    time.sleep(2)
    crash("Places")


def clip(text):
    # the emulator's clipboard, through the shell (Android 10+ needs the app in front, so paste by typing instead)
    adb("shell", "input", "text", text.replace(" ", "%s").replace("&", "\\&").replace("?", "\\?").replace("(", "\\(").replace(")", "\\)"))


adb("install", "-r", "-g", APK, timeout=240)
adb("logcat", "-b", "crash", "-c")
# first open: the shared welcome
adb("shell", "am", "start", "-W", "-n", f"{PKG}/{A}.MainActivity")
time.sleep(4)
shot("First open")
for _ in range(12):
    if find("Use my location", exact=True) is not None:
        break
    for t in ("Start fresh", "Let's start", "Get started", "I agree, carry on", "Start fresh", "Not now", "Skip", "Got it", "Done", "OK"):
        if find(t, exact=True) is not None:
            tap(t, exact=True)
            break
crash("Welcome")
shot("After the welcome (no places yet)")
expect("Use my location", "the empty main screen")

# My location: the progress window (the emulator's location, allowed by -g)
adb("shell", "cmd", "location", "set-location-enabled", "true")
adb("emu", "geo", "fix", "146.69", "-19.31")
tap("Use my location", exact=True)
shot("My location: finding", wait=0.3)
time.sleep(12)
crash("My location")
shot("My location added (Bohle Plains area)")
time.sleep(20)
shot("My location: weather (Open-Meteo live, BOM blocked in CI)")

# the test places
env = dict(os.environ, PLENTY_PKG=PKG)
subprocess.run(["bash", "tools/screens_seed.sh"], env=env, timeout=120)
adb("shell", "am", "start", "-W", "-n", f"{PKG}/{A}.MainActivity")
time.sleep(4)
shot("Bohle Plains: Today (saved BOM answer, Open-Meteo loading)")
time.sleep(12)
shot("Bohle Plains: Today, loaded")
scroll_down(); shot("Today, lower")
scroll_down(); shot("Today, tiles")
scroll_down(); shot("Today, bottom (sources and the note about BOM)")
crash("Today")
for tab in ("Hourly", "Week", "Alerts"):
    tap(tab, exact=True)
    shot(f"Bohle Plains: {tab}")
    crash(tab)
tap("Read the full warning", note=False); time.sleep(4); shot("Alerts: a warning opened")
tap("Week", exact=True); tap("Tue", note=False); shot("Week: a day opened")
tap("Hourly", exact=True)
for chip in ("Wind", "UV", "Humidity", "Feels like"):
    tap(chip, exact=True); shot(f"Hourly chart: {chip}")

# the radar: live BOM pictures over FTP
tap("Radar", exact=True)
shot("Radar: loading", wait=0.5)
time.sleep(25)
crash("Radar")
shot("Radar: Townsville 128 km, latest")
expect("Townsville", "the radar header")
for km in ("64", "256", "512"):
    if tap(km, exact=True):
        time.sleep(15)
        shot(f"Radar: {km} km")
tap("128", exact=True); time.sleep(10)
tap("Pause the radar loop", note=False); shot("Radar: paused")
adb("shell", "input tap 400 1100 & sleep 0.08; input tap 400 1100")
shot("Radar: double-tap zoom")
tap("Change", exact=True); shot("Radar: which radar (nearest first)")
tap("Bowen", note=False); time.sleep(15); shot("Radar: Bowen picked")
tap("Change", exact=True); tap("Always the nearest", note=False); time.sleep(12); shot("Radar: back to the nearest")
crash("Radar controls")

# other places: swipe, and a place outside Australia
tap("Today", exact=True)
adb("shell", "input", "swipe", "900", "1900", "150", "1900", "200"); time.sleep(6); shot("Swiped to the next place")
adb("shell", "input", "swipe", "900", "1900", "150", "1900", "200"); time.sleep(10); shot("Next place (London)")
tap("Radar", exact=True); time.sleep(3); shot("Radar outside Australia")
tap("Alerts", exact=True); shot("Alerts outside Australia")
tap("Today", exact=True)
crash("Other places")

# places: search, links from every map app, short links, Plenty Maps, pick on a map, coordinates
places(); shot("Places")
expect("Enter coordinates or paste a map link", "Places")
tap("Search a town, suburb or postcode", exact=True)
adb("shell", "input", "text", "Magnetic")
time.sleep(10); shot("Places: search Magnetic (BOM blocked in CI, Open-Meteo's places)")
crash("Search")
back(); back()
links = [
    ("Google", "https://www.google.com/maps/place/Palm+Island/@-18.73,146.58,13z"),
    ("Apple", "https://maps.apple.com/?ll=-20.7,147.3&q=Charters"),
    ("OpenStreetMap", "https://www.openstreetmap.org/?mlat=-19.26&mlon=146.82"),
    ("Waze", "https://waze.com/ul?ll=-19.15%2C146.85"),
    ("coordinates", "-19.4,146.9"),
]
for name, link in links:
    places()
    if not tap("Enter coordinates or paste a map link", exact=True):
        break
    if name == "Google":
        shot("Paste a place")
    clip(link)
    time.sleep(1)
    shot(f"Pasted: {name}")
    tap("Add", exact=True)
    time.sleep(8)
    crash(f"Paste {name}")
    shot(f"Added from {name}")
places()
if tap("Enter coordinates or paste a map link", exact=True):
    clip("https://maps.app.goo.gl/AbCdEf123")
    tap("Add", exact=True); time.sleep(2)
    shot("Short link: asks first")
    expect("Look it up", "the short-link question")
    tap("Cancel", exact=True)
crash("Short link")
places()
if tap("Import from Plenty Maps", exact=True):
    shot("Import from Plenty Maps (not installed here: get it)")
    back()
places()
if tap("Pick on a map", exact=True):
    time.sleep(6); shot("Pick on a map")
    adb("shell", "input", "tap", "540", "1100"); time.sleep(1); shot("Pick on a map: tapped")
    tap("Cancel", exact=True)
crash("Pick on a map")
# a place shared from another app (Android's share to Weather)
adb("shell", "am", "start", "-W", "-a", "android.intent.action.SEND", "-t", "text/plain", "--es", "android.intent.extra.TEXT", "'Hinchinbrook https://maps.apple.com/?ll=-18.38,146.24'", "-n", f"{PKG}/{A}.MainActivity")
time.sleep(10); crash("Shared place"); shot("Shared from another app: Hinchinbrook")
adb("shell", "am", "start", "-W", "-a", "android.intent.action.VIEW", "-d", "'geo:0,0?q=-19.25,146.81(Townsville CBD)'", "-n", f"{PKG}/{A}.MainActivity")
time.sleep(10); crash("geo link"); shot("geo: link from Plenty Maps: Townsville CBD")
places(); shot("Places: everything added")
scroll_down(); shot("Places, lower")
for _ in range(4):
    adb("shell", "input", "swipe", "540", "700", "540", "1800", "300")
if tap("More for Cairns", exact=True, note=False):
    shot("Places: a place's menu")
    tap("Move up", exact=True); shot("Places: Cairns moved up")
for _ in range(4):
    adb("shell", "input", "swipe", "540", "700", "540", "1800", "300")
if tap("More for Cairns", exact=True, note=False):
    tap("Share with someone", exact=True); time.sleep(2); shot("Share a place: QR code")
    crash("Share a place")
    tap("Done", exact=True)
back()

# today's forecast for other apps: only Plenty apps may read it (adb's shell isn't one)
out = adb("shell", "content", "query", "--uri", f"content://{PKG}.today/today", both=True)
if "Row:" in out or ("Permission Denial" not in out and "SecurityException" not in out):
    problems.append(f"Today's forecast could be read without the Plenty permission:\n```\n{out[:800]}\n```")
report.append(f"- Today's forecast to adb's shell: {'refused' if 'Permission Denial' in out or 'SecurityException' in out else 'NOT refused'}\n")

# settings, every page Weather has (Settings opens through its alias: the screen itself isn't open to other apps)
SETTINGS = f"{PKG}/{A}.SettingsEntry"
out = adb("shell", "am", "start", "-W", "-n", f"{PKG}/{A}.WeatherSettingsActivity", both=True)
if "Error" not in out and "Permission Denial" not in out and "Security" not in out:
    problems.append("The settings screen itself could be opened by another app (it should only open through SettingsEntry)")
adb("shell", "am", "start", "-W", "-n", SETTINGS)
time.sleep(2.5); crash("Settings"); shot("Settings")
expect("Plenty Connect", "the top of Settings")
scroll_down(); shot("Settings, lower"); scroll_down(); shot("Settings, bottom")
expect("About", "the bottom of Settings")
if has("Advanced", exact=True):
    problems.append("Settings has an Advanced row, but Weather has no advanced settings")
adb("shell", "am", "start", "-W", "-n", SETTINGS); time.sleep(2)
pages = [
    ("Plenty Connect", []),
    ("Weather sources", ["Forecast and outlook", "How to reach Open-Meteo"]),
    ("Weather units", ["Wind"]),
    ("Today screen", []),
    ("Notifications", ["Check every"]),
    ("Permissions", ["Location", "Notifications", "Through Do Not Disturb", "Internet"]),
    ("Make it yours", ["Widgets"]),
    ("Your data", []),
    ("Privacy and security", []),
    ("About", []),
]
for page, opens in pages:
    adb("shell", "am", "start", "-W", "-n", SETTINGS); time.sleep(2)
    if not tap(page, exact=True):
        continue
    shot(f"Settings › {page}")
    crash(page)
    scroll_down(); shot(f"Settings › {page}, lower")
    for row in opens:
        if tap(row, exact=True, note=False):
            shot(f"{page} › {row}")
            crash(f"{page} › {row}")
            back()
    back()
# the connection check (BOM is blocked from GitHub: it should say so in plain words)
adb("shell", "am", "start", "-W", "-n", SETTINGS); time.sleep(2)
if tap("Connection check", exact=True):
    time.sleep(40); crash("Connection check"); shot("Connection check: results")
    tap("Copy results", exact=True); shot("Connection check: copied")
    back()
# a widget's setup (as if a widget were added)
start("WidgetSetupActivity", "--ei", "appWidgetId", "7", name="Widget setup")
tap("Look", exact=True); shot("Widget setup: look"); tap("Now and the next 5 days", exact=True)
tap("Background", exact=True); shot("Widget setup: background"); tap("Dark", exact=True)
tap("Place", exact=True); shot("Widget setup: place"); back()
crash("Widget setup")

with open(os.path.join(OUT, "report.md"), "w") as f:
    f.write("# Plenty Weather tour\n\n## Problems\n\n" + ("\n".join(problems) if problems else "None found.") + "\n\n## Screens\n\n" + "\n".join(report))
print("problems:", len(problems))
