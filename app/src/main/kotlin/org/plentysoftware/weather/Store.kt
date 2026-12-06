package org.plentysoftware.weather

import android.content.Context
import org.json.JSONArray
import org.json.JSONObject
import org.plentysoftware.bin.PlentyBin
import org.plentysoftware.settings.PlentySettingsFile
import java.io.File
import java.util.UUID

/** Everything Weather keeps that isn't the weather itself: settings, in one place. */
class WeatherPrefs(context: Context) {
    private val p = context.applicationContext.getSharedPreferences(FILE, Context.MODE_PRIVATE)

    private fun str(k: String, d: String) = p.getString(k, d) ?: d
    private fun put(k: String, v: String) = p.edit().putString(k, v).apply()
    private fun bool(k: String, d: Boolean) = p.getBoolean(k, d)
    private fun putBool(k: String, v: Boolean) = p.edit().putBoolean(k, v).apply()

    // Temperature, rain and visibility follow Settings › Format (0.20.0); wind and pressure have more choices than
    // metric or imperial, so Weather keeps those two, each following Format until changed.
    var unitWind get() = str("unit_wind", Units.DEFAULT); set(v) = put("unit_wind", v)
    var unitPressure get() = str("unit_pressure", Units.DEFAULT); set(v) = put("unit_pressure", v)

    /** Forecast and written outlook: "bom" (Australia; Open-Meteo elsewhere) or "om". */
    var srcForecast get() = str("src_forecast", BOM); set(v) = put("src_forecast", v)
    /** Current conditions: "bom" (nearest BOM station) or "om". */
    var srcNow get() = str("src_now", BOM); set(v) = put("src_now", v)
    /** Warnings: "bom" or "off". */
    var srcWarnings get() = str("src_warnings", BOM); set(v) = put("src_warnings", v)
    /** Rain radar: "bom" (BOM's radar tiles) or "off". */
    var srcRadar get() = str("src_radar", BOM); set(v) = put("src_radar", v)
    /** Air quality and pollen: "om" or "off". */
    var srcAir get() = str("src_air", OM); set(v) = put("src_air", v)
    /** The Open-Meteo model for hourly and the days after BOM's 7. */
    var model get() = str("om_model", "best_match"); set(v) = put("om_model", v)
    /** How Open-Meteo is reached: "public", "key" or "own". */
    var omMode get() = str("om_mode", "public"); set(v) = put("om_mode", v)
    var omKey get() = str("om_key", ""); set(v) = put("om_key", v.trim())
    var omServer get() = str("om_server", ""); set(v) = put("om_server", v.trim())

    fun openMeteo(): OpenMeteo.Endpoint = when (omMode) {
        "key" -> OpenMeteo.Endpoint(OpenMeteo.PAID, OpenMeteo.PAID_AIR, omKey)
        "own" -> omServer.takeIf { it.startsWith("https://") }?.let { OpenMeteo.Endpoint(it, it, null) }
            ?: OpenMeteo.Endpoint(OpenMeteo.PUBLIC, OpenMeteo.PUBLIC_AIR, null)
        else -> OpenMeteo.Endpoint(OpenMeteo.PUBLIC, OpenMeteo.PUBLIC_AIR, null)
    }

    /** Today screen tiles, in order; the ones not listed are hidden. */
    var tiles: List<String>
        get() = str("tiles", Tiles.ALL.joinToString(",")).split(",").filter { it in Tiles.ALL }
        set(v) = put("tiles", v.joinToString(","))

    var notifyWarnings get() = bool("n_warnings", true); set(v) = putBool("n_warnings", v)
    /** Emergency warnings (cyclones, the most serious storms) get through Do Not Disturb. */
    var urgentThroughDnd get() = bool("n_urgent", true); set(v) = putBool("n_urgent", v)
    var notifyRain get() = bool("n_rain", true); set(v) = putBool("n_rain", v)
    /** Minutes after midnight for the daily forecast; -1 is off. */
    var dailyAt get() = p.getInt("n_daily", -1); set(v) = p.edit().putInt("n_daily", v).apply()
    /** Which places notify: "all" or "first". */
    var notifyPlaces get() = str("n_places", "all"); set(v) = put("n_places", v)
    /** How often warnings are checked, in minutes. */
    var checkEvery get() = p.getInt("n_every", 30).coerceIn(15, 24 * 60); set(v) = p.edit().putInt("n_every", v).apply()

    /** Other Plenty apps on this phone (Plenty Clock's morning read-out) may read today's forecast ([TodayProvider]). */
    var shareToday get() = bool(SHARE_TODAY, true); set(v) = putBool(SHARE_TODAY, v)

    /** How often widgets fetch new weather by themselves, in minutes (0: only when the app is opened). */
    var widgetEvery get() = p.getInt("widget_every", 60); set(v) = p.edit().putInt("widget_every", v).apply()

    var selected get() = p.getInt("selected", 0); set(v) = p.edit().putInt("selected", v).apply()

    /** Weather's settings as they are now: only the ones people choose ([DEFAULTS]), never the key or server. */
    fun toJson(): JSONObject = JSONObject().apply { p.all.toSortedMap().forEach { (k, v) -> if (k in DEFAULTS && v != null) put(k, v) } }

    /**
     * Takes settings from another phone, a Weather file or a settings file: only Weather's own settings, each as the
     * right kind and a value Weather can use ([PlentySettingsFile.applyTo] with [DEFAULTS], [rules] and [GUARDED]).
     * Returns how many changed.
     */
    fun fromJson(o: JSONObject): Int {
        val incoming = LinkedHashMap<String, org.plentysoftware.settings.PlentySettingsRules.Value>()
        o.keys().forEach { k -> if (k in DEFAULTS) PlentySettingsFile.plainValue(o.opt(k))?.let { incoming[k] = it } }
        return PlentySettingsFile.applyTo(p, incoming, anyKeys = false, defaults = DEFAULTS, guarded = GUARDED)
    }

    companion object {
        const val BOM = "bom"
        const val OM = "om"
        const val FILE = "plenty_weather"
        const val SHARE_TODAY = "share_today"

        /**
         * Every setting people can change in Weather, with its default (and so its kind), so a settings file, Move your
         * data or another phone gives a new phone all of them. The Open-Meteo key and server are never among them.
         */
        val DEFAULTS: Map<String, Any> = mapOf(
            "unit_wind" to Units.DEFAULT, "unit_pressure" to Units.DEFAULT,
            "src_forecast" to BOM, "src_now" to BOM, "src_warnings" to BOM, "src_radar" to BOM, "src_air" to OM,
            "om_model" to "best_match", "om_mode" to "public",
            "tiles" to Tiles.ALL.joinToString(","),
            "n_warnings" to true, "n_urgent" to true, "n_rain" to true, "n_daily" to -1, "n_places" to "all", "n_every" to 30,
            SHARE_TODAY to true, "widget_every" to 60,
        )

        /**
         * Settings a file may not set: "how Open-Meteo is reached" only back to the free service (the key or server
         * that goes with the others never travels), and which place is showing (this phone's).
         */
        val GUARDED: Map<String, Any?> = mapOf("om_mode" to "public", "selected" to null)

        /** The values each text setting may have. */
        fun rules(): Map<String, (String) -> Boolean> {
            val src = setOf(BOM, OM)
            val onOff = setOf(BOM, "off")
            return mapOf(
                "unit_wind" to { v: String -> v in setOf(Units.DEFAULT, Units.KMH, Units.MS, Units.KN, Units.MPH, Units.BFT) },
                "unit_pressure" to { v: String -> v in setOf(Units.DEFAULT, Units.HPA, Units.INHG, Units.MMHG) },
                "src_forecast" to { v: String -> v in src }, "src_now" to { v: String -> v in src },
                "src_warnings" to { v: String -> v in onOff }, "src_radar" to { v: String -> v in onOff },
                "src_air" to { v: String -> v in setOf(OM, "off") },
                "om_model" to { v: String -> OpenMeteo.models.any { it.first == v } },
                "om_mode" to { v: String -> v in setOf("public", "key", "own") },
                "tiles" to { v: String -> v.isEmpty() || v.split(",").all { it in Tiles.ALL } },
                "n_places" to { v: String -> v in setOf("all", "first") },
            )
        }

        /**
         * Registers Weather's settings files with the shared code (from [WeatherApp]): Weather's settings and the
         * radar's range and picks go in settings files, Move your data, Export everything and phone sync, with their
         * defaults; the widgets' own choices (tied to this phone's home screen) and Weather's sync state stay here.
         */
        fun register() {
            PlentySettingsFile.addFile(FILE, DEFAULTS)
            GUARDED.forEach { (k, safe) -> PlentySettingsFile.protect(FILE, k, safe) }
            // this phone's own: the place showing, and how this phone reaches Open-Meteo with a key or its own server
            PlentySettingsFile.phoneOnly(FILE, "selected", "om_key", "om_server")
            PlentySettingsFile.addFile(RadarPrefs.FILE, mapOf("km" to 128))
            org.plentysoftware.settings.PlentySettingsRules.appTextRules = org.plentysoftware.settings.PlentySettingsRules.appTextRules + rules()
        }
    }
}

/** The places weather is shown for, in order, kept in a small file. */
object Places {
    private const val FILE = "places.json"
    const val MINE = "mine"

    private fun file(c: Context) = File(c.filesDir, FILE)

    fun all(c: Context): List<Place> = synchronized(this) {
        try {
            val a = JSONArray(file(c).readText())
            (0 until a.length()).mapNotNull { a.optJSONObject(it)?.let(::fromJson) }
        } catch (_: Exception) {
            emptyList()
        }
    }

    fun save(c: Context, list: List<Place>) {
        val changed = synchronized(this) {
            val before = signature(all(c))
            val tmp = File(c.filesDir, "$FILE.tmp")
            tmp.writeText(JSONArray(list.map(::toJson)).toString())
            tmp.renameTo(file(c))
            before != signature(list)
        }
        // only a real change to your places is synced (not a time zone or BOM place learned along the way)
        if (changed) WeatherSync.placesChanged(c)
    }

    /** What makes your places yours: which, in what order, named what, where (My location isn't synced). */
    private fun signature(list: List<Place>) = list.filter { !it.mine }.joinToString("|") { "${it.id};${it.name};${it.area};${it.lat};${it.lon}" }

    fun add(c: Context, p: Place): Place {
        val list = all(c)
        // the same spot twice (within 2 km) isn't added again
        list.firstOrNull { !it.mine && !p.mine && Geo.km(it.lat, it.lon, p.lat, p.lon) < 2 }?.let { return it }
        val added = if (p.mine) p.copy(id = MINE) else p.copy(id = p.id.ifBlank { UUID.randomUUID().toString() })
        save(c, if (p.mine) listOf(added) + list.filter { !it.mine } else list + added)
        return added
    }

    fun update(c: Context, p: Place) = save(c, all(c).map { if (it.id == p.id) p else it })

    /** Removing a place puts it in the recycle bin for 30 days. */
    fun remove(c: Context, p: Place) {
        if (!p.mine) PlentyBin.put(c, BIN_KIND, p.name, p.area, toJson(p).toString())
        save(c, all(c).filter { it.id != p.id })
        WeatherRepo.forget(c, p.id)
    }

    fun move(c: Context, from: Int, to: Int) {
        val list = all(c).toMutableList()
        if (from !in list.indices || to !in list.indices) return
        list.add(to, list.removeAt(from))
        save(c, list)
    }

    const val BIN_KIND = "weather_place"

    fun restore(c: Context, data: String): Boolean = try {
        fromJson(JSONObject(data))?.let { add(c, it); true } ?: false
    } catch (_: Exception) {
        false
    }

    fun toJson(p: Place): JSONObject = JSONObject()
        .put("id", p.id).put("name", p.name).put("area", p.area).put("lat", p.lat).put("lon", p.lon)
        .put("mine", p.mine).put("geohash", p.geohash ?: JSONObject.NULL).put("tz", p.timezone ?: JSONObject.NULL)

    fun fromJson(o: JSONObject): Place? {
        val lat = o.optDoubleOrNull("lat") ?: return null
        val lon = o.optDoubleOrNull("lon") ?: return null
        if (!Geo.valid(lat, lon)) return null
        return Place(
            id = o.optString("id").ifBlank { UUID.randomUUID().toString() },
            name = o.optString("name").take(80).ifBlank { Geo.describe(lat, lon) },
            area = o.optString("area").take(120),
            lat = lat, lon = lon,
            mine = o.optBoolean("mine", false),
            geohash = o.optStringOrNull("geohash")?.filter { it.isLetterOrDigit() }?.take(9),
            timezone = o.optStringOrNull("tz"),
        )
    }
}

/** The Today screen's detail tiles. */
object Tiles {
    const val WIND = "wind"
    const val RAIN = "rain"
    const val AIR = "air"
    const val HUMIDITY = "humidity"
    const val UV = "uv"
    const val VISIBILITY = "visibility"
    const val PRESSURE = "pressure"
    const val FEELS = "feels"
    const val SUN = "sun"
    const val MOON = "moon"
    const val FIRE = "fire"
    const val POLLEN = "pollen"
    val ALL = listOf(WIND, RAIN, AIR, HUMIDITY, UV, VISIBILITY, PRESSURE, FEELS, SUN, MOON, FIRE, POLLEN)
}
