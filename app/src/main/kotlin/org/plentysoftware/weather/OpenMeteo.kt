package org.plentysoftware.weather

import org.json.JSONArray
import org.json.JSONObject

/**
 * Open-Meteo (open-meteo.com): free, open-source weather models for anywhere, including BOM's own ACCESS-G model.
 * It fills in what BOM's feed doesn't have (hourly detail, 14 days, air quality, the next hour in 15-minute steps)
 * and is the whole forecast outside Australia.
 *
 * Three ways to reach it (Settings › Weather sources): the free public service (non-commercial use, no key), your own
 * API key (Open-Meteo's paid service), or your own Open-Meteo server.
 */
object OpenMeteo {
    const val PUBLIC = "https://api.open-meteo.com"
    const val PAID = "https://customer-api.open-meteo.com"
    const val PUBLIC_AIR = "https://air-quality-api.open-meteo.com"
    const val PAID_AIR = "https://customer-air-quality-api.open-meteo.com"
    const val GEOCODING = "https://geocoding-api.open-meteo.com"

    /** The models people can choose; "best_match" lets Open-Meteo pick the best for each place. */
    val models = listOf(
        "best_match" to "Best match",
        "bom_access_global" to "BOM ACCESS-G",
        "ecmwf_ifs025" to "ECMWF IFS",
        "ecmwf_aifs025_single" to "ECMWF AIFS (AI)",
        "gfs_seamless" to "NOAA GFS",
        "icon_seamless" to "DWD ICON",
        "gem_seamless" to "Canada GEM",
        "jma_seamless" to "Japan JMA",
        "ukmo_seamless" to "UK Met Office",
        "meteofrance_seamless" to "Météo-France",
    )

    /** Where requests go and how they're signed, from Settings. */
    data class Endpoint(val base: String, val airBase: String, val key: String?) {
        fun withKey(url: String) = if (key.isNullOrBlank()) url else "$url&apikey=${Net.enc(key)}"
    }

    private const val CURRENT = "temperature_2m,apparent_temperature,relative_humidity_2m,dew_point_2m,is_day,precipitation," +
        "weather_code,cloud_cover,pressure_msl,wind_speed_10m,wind_direction_10m,wind_gusts_10m,visibility"
    private const val HOURLY = "temperature_2m,apparent_temperature,precipitation_probability,precipitation,weather_code," +
        "wind_speed_10m,wind_direction_10m,wind_gusts_10m,relative_humidity_2m,uv_index,is_day"
    private const val DAILY = "weather_code,temperature_2m_max,temperature_2m_min,precipitation_sum,precipitation_probability_max," +
        "uv_index_max,wind_speed_10m_max,wind_direction_10m_dominant,sunrise,sunset,relative_humidity_2m_min,relative_humidity_2m_max"

    fun forecastUrl(e: Endpoint, lat: Double, lon: Double, model: String): String = e.withKey(
        "${e.base.trimEnd('/')}/v1/forecast?latitude=${coord(lat)}&longitude=${coord(lon)}" +
            "&current=$CURRENT&hourly=$HOURLY&daily=$DAILY&minutely_15=precipitation" +
            "&forecast_days=14&forecast_hours=48&forecast_minutely_15=8&past_minutely_15=0" +
            "&timezone=auto&timeformat=unixtime" + (if (model.isNotBlank() && model != "best_match") "&models=${Net.enc(model)}" else ""),
    )

    fun airUrl(e: Endpoint, lat: Double, lon: Double) = e.withKey(
        "${e.airBase.trimEnd('/')}/v1/air-quality?latitude=${coord(lat)}&longitude=${coord(lon)}" +
            "&current=us_aqi,pm2_5,pm10,ozone,grass_pollen,birch_pollen,alder_pollen,olive_pollen,mugwort_pollen,ragweed_pollen" +
            "&timezone=auto&timeformat=unixtime",
    )

    fun searchUrl(text: String) = "$GEOCODING/v1/search?name=${Net.enc(text)}&count=12&language=en&format=json"

    /** Places for a name, worldwide. */
    fun search(text: String): List<Place> = parseSearch(Net.get(searchUrl(text)))

    // the 4th decimal is about 10 m: plenty, and no more precise than it needs to be
    private fun coord(v: Double) = String.format(java.util.Locale.US, "%.4f", v)

    // ---------------------------------------------------------------- parsing

    fun parseSearch(json: String): List<Place> {
        val a = JSONObject(json).optJSONArray("results") ?: return emptyList()
        return (0 until a.length()).mapNotNull { i ->
            val o = a.optJSONObject(i) ?: return@mapNotNull null
            val lat = o.optDoubleOrNull("latitude") ?: return@mapNotNull null
            val lon = o.optDoubleOrNull("longitude") ?: return@mapNotNull null
            val area = listOfNotNull(o.optStringOrNull("admin1"), o.optStringOrNull("country")).distinct().joinToString(", ")
            Place(
                id = "om-" + (o.optStringOrNull("id") ?: Geo.geohash(lat, lon, 8)),
                name = o.optString("name"),
                area = area,
                lat = lat, lon = lon,
                timezone = o.optStringOrNull("timezone"),
            )
        }
    }

    class Forecast(val now: Now?, val hours: List<Hour>, val days: List<Day>, val nextHour: List<Quarter>, val timezone: String?)

    fun parseForecast(json: String): Forecast {
        val root = JSONObject(json)
        val tz = root.optStringOrNull("timezone")
        val c = root.optJSONObject("current")
        val now = c?.let {
            val day = it.optDoubleOrNull("is_day")?.let { d -> d >= 1 } ?: true
            Now(
                tempC = it.optDoubleOrNull("temperature_2m"),
                feelsC = it.optDoubleOrNull("apparent_temperature"),
                humidity = it.optDoubleOrNull("relative_humidity_2m")?.toInt(),
                dewPointC = it.optDoubleOrNull("dew_point_2m"),
                windKmh = it.optDoubleOrNull("wind_speed_10m"),
                gustKmh = it.optDoubleOrNull("wind_gusts_10m"),
                windFrom = it.optDoubleOrNull("wind_direction_10m"),
                windPoint = it.optDoubleOrNull("wind_direction_10m")?.let(Geo::compass),
                pressureHpa = it.optDoubleOrNull("pressure_msl"),
                // Open-Meteo gives metres
                visibilityKm = it.optDoubleOrNull("visibility")?.div(1000),
                rainSince9amMm = null,
                cloudPercent = it.optDoubleOrNull("cloud_cover")?.toInt(),
                code = Condition.fromWmo(it.optDoubleOrNull("weather_code")?.toInt()),
                isNight = !day,
                station = null,
                observedAt = it.optDoubleOrNull("time")?.let { s -> (s * 1000).toLong() },
            )
        }
        val h = root.optJSONObject("hourly")
        val hours = if (h == null) emptyList() else {
            val time = h.optJSONArray("time") ?: JSONArray()
            (0 until time.length()).map { i ->
                Hour(
                    at = time.optLong(i) * 1000,
                    tempC = h.at("temperature_2m", i),
                    feelsC = h.at("apparent_temperature", i),
                    rainChance = h.at("precipitation_probability", i)?.toInt(),
                    rainMm = h.at("precipitation", i),
                    windKmh = h.at("wind_speed_10m", i),
                    gustKmh = h.at("wind_gusts_10m", i),
                    windFrom = h.at("wind_direction_10m", i),
                    humidity = h.at("relative_humidity_2m", i)?.toInt(),
                    uv = h.at("uv_index", i),
                    code = Condition.fromWmo(h.at("weather_code", i)?.toInt()),
                    isNight = h.at("is_day", i)?.let { it < 1 } ?: false,
                )
            }
        }
        val d = root.optJSONObject("daily")
        val days = if (d == null) emptyList() else {
            val time = d.optJSONArray("time") ?: JSONArray()
            (0 until time.length()).map { i ->
                Day(
                    date = time.optLong(i) * 1000,
                    minC = d.at("temperature_2m_min", i),
                    maxC = d.at("temperature_2m_max", i),
                    rainChance = d.at("precipitation_probability_max", i)?.toInt(),
                    rainMinMm = null,
                    rainMaxMm = d.at("precipitation_sum", i),
                    uvMax = d.at("uv_index_max", i),
                    windKmh = d.at("wind_speed_10m_max", i),
                    windFrom = d.at("wind_direction_10m_dominant", i),
                    humidityMin = d.at("relative_humidity_2m_min", i)?.toInt(),
                    humidityMax = d.at("relative_humidity_2m_max", i)?.toInt(),
                    sunrise = d.at("sunrise", i)?.let { (it * 1000).toLong() },
                    sunset = d.at("sunset", i)?.let { (it * 1000).toLong() },
                    code = Condition.fromWmo(d.at("weather_code", i)?.toInt()),
                    short = null, text = null,
                    source = "Models",
                )
            }
        }
        val m = root.optJSONObject("minutely_15")
        val quarters = if (m == null) emptyList() else {
            val time = m.optJSONArray("time") ?: JSONArray()
            (0 until time.length()).mapNotNull { i -> m.at("precipitation", i)?.let { Quarter(time.optLong(i) * 1000, it) } }
        }
        return Forecast(now, hours, days, quarters, tz)
    }

    fun parseAir(json: String): Air? {
        val c = JSONObject(json).optJSONObject("current") ?: return null
        fun sum(vararg keys: String): Double? = keys.mapNotNull { c.optDoubleOrNull(it) }.takeIf { it.isNotEmpty() }?.sum()
        return Air(
            index = c.optDoubleOrNull("us_aqi")?.toInt(),
            pm25 = c.optDoubleOrNull("pm2_5"),
            pm10 = c.optDoubleOrNull("pm10"),
            ozone = c.optDoubleOrNull("ozone"),
            pollenGrass = c.optDoubleOrNull("grass_pollen"),
            pollenTree = sum("birch_pollen", "alder_pollen", "olive_pollen"),
            pollenWeed = sum("mugwort_pollen", "ragweed_pollen"),
        )
    }

    private fun JSONObject.at(key: String, i: Int): Double? {
        val a = optJSONArray(key) ?: return null
        if (i >= a.length() || a.isNull(i)) return null
        return a.optDouble(i).takeIf { !it.isNaN() }
    }
}
