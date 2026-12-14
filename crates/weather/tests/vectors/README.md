# Test vectors

Saved answers and files the engine is checked against. If the engine disagrees with a vector, the engine is wrong:
never change a vector to make a test pass.

## Real answers (fetched once with curl, 14 December 2026, about 18:15 AEST, User-Agent `PlentyWeather/0.21.0`)

- `om-forecast-bohle-plains.json`: `https://api.open-meteo.com/v1/forecast?latitude=-19.3100&longitude=146.7300&…` with exactly 0.20.4's `current`, `hourly`, `daily`, `minutely_15` and `forecast_days=14&forecast_hours=48&forecast_minutely_15=8&past_minutely_15=0&timezone=auto&timeformat=unixtime`
- `om-forecast-bohle-plains-access-g.json`: the same with `&models=bom_access_global` (its `current` comes back null)
- `om-forecast-london.json`: the same for 51.5074, -0.1278
- `om-air-bohle-plains.json`, `om-air-london.json`: `https://air-quality-api.open-meteo.com/v1/air-quality?…&current=us_aqi,pm2_5,pm10,ozone,grass_pollen,birch_pollen,alder_pollen,olive_pollen,mugwort_pollen,ragweed_pollen&timezone=auto&timeformat=unixtime`
- `om-search-townsville.json`, `om-search-nothing.json`: `https://geocoding-api.open-meteo.com/v1/search?name=…&count=12&language=en&format=json`
- `ftp-welcome.txt`: BOM's FTP welcome (a 220 reply over 30 lines, CRLF), `ftp://ftp.bom.gov.au/`
- `ftp-session.txt`: the control conversation for one picture (`PASV`, `TYPE I`, `SIZE`, `RETR`, 227/200/213/150/226) and a missing file (550); `>` lines are curl's commands, `<` the server's replies
- `ftp-nlst-radar-idr106.txt`: the `IDR106*` (Townsville), `IDR19*` and `IDR00004` lines of `NLST` in `/anon/gen/radar`
- `IDR1063.T.202612140814.png`: one Townsville 128 km picture (1705 bytes)

## Real answers (fetched once with curl, 15 December 2026, User-Agent `PlentyWeather/0.21.0 (+https://github.com/plentysoftware/plenty-weather)`)

- `osm-reverse-london.json`: `https://nominatim.openstreetmap.org/reverse?format=jsonv2&lat=51.5000&lon=-0.1200&zoom=10&accept-language=en`
- `osm-reverse-queenstown.json`: the same for -45.0312, 168.6626
- `osm-reverse-sea.json`: the same for 0, -140 (out at sea: `{"error":"Unable to geocode"}`)

## Made by hand

- `bom-*.json`: BOM's API answered 403 to this computer's requests (with the app's own User-Agent), so these follow
  the shapes BOM's API sends (as 0.20.4's `WeatherTest` and Socket Weather read them), around 14 December 2026, for
  Bohle Plains (`rk864u`). Replace them with real answers fetched from a phone in Australia when one is at hand.
- `plenty-weather-2026-12-14-0930.json`: a Weather file exactly as 0.20.4's `WeatherData.export` writes it (Android's
  `JSONObject.toString(2)`: two spaces, `"/"` as `"\/"`, a whole double without `.0`, settings sorted by key, no new
  line at the end).
- `plenty-weather-2025-03-01-0700-old.json`: an older, untidy file: My location in it, a place with no id, name or
  area and its latitude as text, a place within 2 km of another, a place at 0, 0, and settings a file mustn't set.
- `places.json`: `files/places.json` as 0.20.4 writes it (`JSONArray.toString()`).
