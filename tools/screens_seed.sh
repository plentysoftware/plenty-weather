#!/usr/bin/env bash
# Test data for the screen checks: three places (Aitkenvale with BOM's forecast, a warning and the radar; Cairns;
# London, outside Australia), so every tab is drawn with something in it. BOM's service doesn't answer GitHub's
# computers, so Aitkenvale gets a saved BOM answer (made here, in BOM's own shape); Open-Meteo answers live.
# Run by plenty-apps' screens.py after first open (and by tools/tour.py), with adb on hand and PLENTY_PKG set.
set -euo pipefail
PKG="${PLENTY_PKG:?}"
# a release build can't be written to from adb: nothing to add (the check runs with the app as a new person sees it)
if ! adb shell run-as "$PKG" true >/dev/null 2>&1; then echo "not a debug build: no test data"; exit 0; fi
adb shell am force-stop "$PKG"
python3 - /tmp/weather-seed <<'PY'
import json, os, sys, time, datetime as dt
out = sys.argv[1]; os.makedirs(out, exist_ok=True)
now = dt.datetime.now(dt.timezone.utc).replace(microsecond=0)
z = lambda t: t.strftime("%Y-%m-%dT%H:%M:%SZ")
places = [
    {"id": "seed-aitkenvale", "name": "Aitkenvale", "area": "QLD 4814", "lat": -19.26, "lon": 146.78, "mine": False, "geohash": "rk86kv", "tz": "Australia/Brisbane"},
    {"id": "seed-cairns", "name": "Cairns", "area": "QLD 4870", "lat": -16.92, "lon": 145.77, "mine": False, "geohash": "rhzxkg", "tz": "Australia/Brisbane"},
    {"id": "seed-london", "name": "London", "area": "England, United Kingdom", "lat": 51.51, "lon": -0.13, "mine": False, "geohash": None, "tz": "Europe/London"},
]
json.dump(places, open(f"{out}/places.json", "w"))
# BOM's shapes, for Townsville in the wet season
bris = dt.timezone(dt.timedelta(hours=10))
mid = dt.datetime.now(bris).replace(hour=0, minute=0, second=0, microsecond=0)
icons = ["mostly_sunny", "storm", "shower", "rain", "partly_cloudy", "sunny", "storm"]
daily = {"data": [{
    "date": z((mid + dt.timedelta(days=i)).astimezone(dt.timezone.utc)), "temp_max": 32 + (i % 3), "temp_min": 24 if i else None,
    "rain": {"chance": [30, 70, 60, 80, 20, 5, 70][i], "amount": {"min": 0 if i % 2 == 0 else 2, "max": [2, 15, 8, 25, 1, None, 20][i], "units": "mm"}},
    "uv": {"category": "extreme", "max_index": 13, "start_time": z((mid + dt.timedelta(days=i, hours=7, minutes=30)).astimezone(dt.timezone.utc)), "end_time": z((mid + dt.timedelta(days=i, hours=16, minutes=40)).astimezone(dt.timezone.utc))},
    "astronomical": {"sunrise_time": z((mid + dt.timedelta(days=i, hours=5, minutes=32)).astimezone(dt.timezone.utc)), "sunset_time": z((mid + dt.timedelta(days=i, hours=18, minutes=41)).astimezone(dt.timezone.utc))},
    "icon_descriptor": icons[i], "short_text": ["Hot and humid.", "Storms likely.", "Showers.", "Rain at times.", "Partly cloudy.", "Sunny.", "Storms likely."][i],
    "extended_text": ["Hot and humid. Partly cloudy. The chance of a thunderstorm in the afternoon and evening. Winds northeasterly 15 to 25 km/h." , "Cloudy. High chance of thunderstorms.", "Showers.", "Rain at times.", "Partly cloudy.", "Sunny.", "Storms likely."][i],
    "fire_danger": "Moderate"} for i in range(7)]}
hourly = {"data": [{
    "time": z(now.replace(minute=0, second=0) + dt.timedelta(hours=h)), "temp": 31 - abs(6 - h % 24) * 0.6, "temp_feels_like": 35 - abs(6 - h % 24) * 0.6,
    "rain": {"chance": [10, 20, 40, 60, 40, 20][h % 6], "amount": {"min": 0, "max": [0, 0, 1, 3, 1, 0][h % 6]}},
    "wind": {"speed_kilometre": 15 + h % 10, "direction": "NE", "gust_speed_kilometre": 28 + h % 10}, "relative_humidity": 70,
    "uv": max(0, 12 - abs(3 - h) * 2), "icon_descriptor": ["mostly_sunny", "partly_cloudy", "shower", "storm", "shower", "partly_cloudy"][h % 6], "is_night": h % 24 > 9} for h in range(48)]}
obs = {"metadata": {"issue_time": z(now - dt.timedelta(minutes=8))}, "data": {"temp": 31.4, "temp_feels_like": 36.0, "wind": {"speed_kilometre": 19, "direction": "NE"}, "gust": {"speed_kilometre": 30}, "rain_since_9am": 0.4, "humidity": 66, "station": {"name": "Townsville"}}}
warnings = {"data": [{"id": "QLD_PW014_IDQ21035", "type": "severe_thunderstorm_warning", "title": "Severe Thunderstorm Warning for Townsville and Herbert and Lower Burdekin",
    "short_title": "Severe Thunderstorm Warning", "state": "QLD", "warning_group_type": "major", "issue_time": z(now - dt.timedelta(minutes=40)), "expiry_time": z(now + dt.timedelta(hours=3)), "phase": "new"},
    {"id": "QLD_FL_WATCH", "type": "flood_watch", "title": "Flood Watch for the Ross and Aitkenvale Rivers", "short_title": "Flood Watch", "state": "QLD", "warning_group_type": "minor", "issue_time": z(now - dt.timedelta(hours=5)), "expiry_time": z(now + dt.timedelta(days=1)), "phase": "update"}]}
raw = {"bomObs": json.dumps(obs), "bomDaily": json.dumps(daily), "bomHourly": json.dumps(hourly), "bomWarnings": json.dumps(warnings), "om": None, "air": None, "at": 1}
os.makedirs(f"{out}/weather", exist_ok=True)
json.dump(raw, open(f"{out}/weather/seed-aitkenvale.json", "w"))
# the made-up person has already been told of these two warnings (0.20.4's seen list, taken over at the first start):
# otherwise their notice drops down over the first screens just as the check reads them (Join Plenty Connect, 19 Dec)
def ms(t):
    return int(dt.datetime.strptime(t, "%Y-%m-%dT%H:%M:%SZ").replace(tzinfo=dt.timezone.utc).timestamp() * 1000)
seen = "".join(f'<long name="seed-aitkenvale|{x["id"]}|{ms(x["issue_time"])}" value="{int(time.time() * 1000)}" />' for x in warnings["data"])
os.makedirs(f"{out}/shared_prefs", exist_ok=True)
open(f"{out}/shared_prefs/plenty_weather_seen.xml", "w").write("<?xml version='1.0' encoding='utf-8' standalone='yes' ?><map>" + seen + "</map>")
PY
adb push /tmp/weather-seed /data/local/tmp/ >/dev/null
adb shell chmod -R 755 /data/local/tmp/weather-seed
adb shell run-as "$PKG" sh -c "'mkdir -p files/weather && cp /data/local/tmp/weather-seed/places.json files/places.json && cp /data/local/tmp/weather-seed/weather/seed-aitkenvale.json files/weather/seed-aitkenvale.json && mkdir -p shared_prefs && cp /data/local/tmp/weather-seed/shared_prefs/plenty_weather_seen.xml shared_prefs/plenty_weather_seen.xml'"
adb shell rm -rf /data/local/tmp/weather-seed
echo "seeded"
