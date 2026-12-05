package org.plentysoftware.weather

import android.content.Context
import org.json.JSONObject
import java.io.File
import java.time.Instant
import java.time.ZoneId
import kotlin.math.abs

/**
 * Fetches the weather for a place and puts the sources together. Each source's last answer is kept on the phone
 * (only on the phone), so the app opens straight away with the last weather and still shows something offline.
 * If one source fails, the others still show, and the screen says which part is old.
 */
object WeatherRepo {
    /** Weather this fresh isn't fetched again unless asked (pull to refresh). */
    const val FRESH_MS = 10 * 60 * 1000L

    /** The raw answers kept for one place. */
    class Raw(
        val bomObs: String? = null,
        val bomDaily: String? = null,
        val bomHourly: String? = null,
        val bomWarnings: String? = null,
        val om: String? = null,
        val air: String? = null,
        val fetchedAt: Long = 0,
        val problems: List<String> = emptyList(),
    ) {
        fun toJson() = JSONObject().put("bomObs", bomObs).put("bomDaily", bomDaily).put("bomHourly", bomHourly)
            .put("bomWarnings", bomWarnings).put("om", om).put("air", air).put("at", fetchedAt)

        companion object {
            fun of(o: JSONObject) = Raw(
                o.optStringOrNull("bomObs"), o.optStringOrNull("bomDaily"), o.optStringOrNull("bomHourly"),
                o.optStringOrNull("bomWarnings"), o.optStringOrNull("om"), o.optStringOrNull("air"), o.optLong("at"),
            )
        }
    }

    private fun dir(c: Context) = File(c.filesDir, "weather").apply { mkdirs() }
    private fun file(c: Context, id: String) = File(dir(c), id.filter { it.isLetterOrDigit() || it == '-' }.take(60) + ".json")

    fun cached(c: Context, place: Place): Weather? = raw(c, place.id)?.let { combine(place, it, WeatherPrefs(c)) }

    private fun raw(c: Context, id: String): Raw? = try {
        Raw.of(JSONObject(file(c, id).readText()))
    } catch (_: Exception) {
        null
    }

    fun forget(c: Context, id: String) {
        file(c, id).delete()
    }

    /** Fetch this place's weather again next time, but keep showing what's kept until then. */
    fun markStale(c: Context, id: String) {
        val r = raw(c, id) ?: return
        runCatching { file(c, id).writeText(Raw(r.bomObs, r.bomDaily, r.bomHourly, r.bomWarnings, r.om, r.air, 1).toJson().toString()) }
    }

    fun isFresh(c: Context, place: Place) = (raw(c, place.id)?.fetchedAt ?: 0) > System.currentTimeMillis() - FRESH_MS

    /** When the weather for [place] last came in, or 0. */
    fun fetchedAt(c: Context, place: Place) = raw(c, place.id)?.fetchedAt ?: 0

    /** Every weather request runs on these, side by side (one place's six at once, and a second place's too). */
    private val pool = java.util.concurrent.Executors.newFixedThreadPool(8) { r -> Thread(r, "weather").apply { isDaemon = true } }

    /** How the last fetch went, per source: for the connection check and the note on screen. */
    class Attempt(val what: String, val ok: Boolean, val ms: Long, val why: String?)

    @Volatile
    var lastAttempts: List<Attempt> = emptyList()
        private set

    /**
     * Fetches everything for [place] (call away from the main thread), keeps it, and returns it put together.
     *
     * 0.2.0: every source is asked at the same time, and [progress] gets the weather put together so far each time
     * one answers, so the screen fills in as the answers arrive instead of waiting for the slowest. A source that
     * fails keeps its last answer. If nothing at all came back and nothing was kept, nothing is saved, so the next
     * open tries again straight away (0.1.0 saved an empty answer as "fresh" and didn't try again for 10 minutes).
     */
    fun fetch(c: Context, place: Place, progress: ((Place, Weather) -> Unit)? = null): Pair<Place, Weather> {
        val prefs = WeatherPrefs(c)
        val old = raw(c, place.id)
        var p = place
        val useBom = p.inAustralia && (prefs.srcForecast == WeatherPrefs.BOM || prefs.srcNow == WeatherPrefs.BOM || prefs.srcWarnings == WeatherPrefs.BOM)
        val got = java.util.concurrent.ConcurrentHashMap<String, String>()
        val attempts = java.util.Collections.synchronizedList(ArrayList<Attempt>())
        val problems = java.util.Collections.synchronizedList(ArrayList<String>())
        val lock = Any()

        fun partial(): Weather = combine(
            p,
            Raw(
                got[BOM_OBS] ?: old?.bomObs, got[BOM_DAILY] ?: old?.bomDaily, got[BOM_HOURLY] ?: old?.bomHourly,
                got[BOM_WARN] ?: old?.bomWarnings, got[OM] ?: old?.om, got[AIR] ?: old?.air,
                if (got.isEmpty()) old?.fetchedAt ?: 0 else System.currentTimeMillis(), ArrayList(problems),
            ),
            prefs,
        )

        fun ask(key: String, what: String, get: () -> String): java.util.concurrent.Future<*> = pool.submit {
            val t = System.currentTimeMillis()
            try {
                val s = get()
                JSONObject(s) // only keep answers that are real JSON
                got[key] = s
                attempts.add(Attempt(what, true, System.currentTimeMillis() - t, null))
            } catch (e: Exception) {
                problems.add(what)
                attempts.add(Attempt(what, false, System.currentTimeMillis() - t, Net.why(e)))
            }
            if (progress != null) synchronized(lock) { runCatching { progress(p, partial()) } }
        }

        val jobs = ArrayList<java.util.concurrent.Future<*>>()
        val e = prefs.openMeteo()
        jobs.add(ask(OM, "Open-Meteo") { Net.get(OpenMeteo.forecastUrl(e, p.lat, p.lon, prefs.model)) })
        if (prefs.srcAir == WeatherPrefs.OM) jobs.add(ask(AIR, "air quality") { Net.get(OpenMeteo.airUrl(e, p.lat, p.lon)) })
        if (useBom) {
            // BOM wants its own place for the point: looked up once, then kept with the place
            if (p.geohash == null) {
                val t = System.currentTimeMillis()
                val found = try {
                    Bom.nearestOrThrow(p.lat, p.lon)
                } catch (ex: Exception) {
                    attempts.add(Attempt("BOM place lookup", false, System.currentTimeMillis() - t, Net.why(ex)))
                    null
                }
                if (found != null) attempts.add(Attempt("BOM place lookup", true, System.currentTimeMillis() - t, null))
                p = p.copy(geohash = found?.geohash ?: Geo.geohash(p.lat, p.lon, 7))
            }
            val gh = p.geohash!!
            if (prefs.srcNow == WeatherPrefs.BOM) jobs.add(ask(BOM_OBS, "BOM observations") { Bom.observations(gh) })
            if (prefs.srcForecast == WeatherPrefs.BOM) {
                jobs.add(ask(BOM_DAILY, "BOM forecast") { Bom.daily(gh) })
                jobs.add(ask(BOM_HOURLY, "BOM hourly") { Bom.hourly(gh) })
            }
            if (prefs.srcWarnings == WeatherPrefs.BOM) jobs.add(ask(BOM_WARN, "BOM warnings") { Bom.warnings(gh) })
        }
        jobs.forEach { runCatching { it.get(Net.CALL_SECONDS + 5, java.util.concurrent.TimeUnit.SECONDS) } }
        lastAttempts = ArrayList(attempts)

        val bomOn = useBom
        val raw = Raw(
            if (bomOn && prefs.srcNow == WeatherPrefs.BOM) got[BOM_OBS] ?: old?.bomObs else null,
            if (bomOn && prefs.srcForecast == WeatherPrefs.BOM) got[BOM_DAILY] ?: old?.bomDaily else null,
            if (bomOn && prefs.srcForecast == WeatherPrefs.BOM) got[BOM_HOURLY] ?: old?.bomHourly else null,
            if (bomOn && prefs.srcWarnings == WeatherPrefs.BOM) got[BOM_WARN] ?: old?.bomWarnings else null,
            got[OM] ?: old?.om,
            if (prefs.srcAir == WeatherPrefs.OM) got[AIR] ?: old?.air else null,
            // nothing at all came back: the old answers keep their time, so "Updated" stays true
            if (got.isEmpty()) old?.fetchedAt ?: 0 else System.currentTimeMillis(),
            ArrayList(problems),
        )
        if (got.isNotEmpty() || old != null) {
            try {
                val f = file(c, p.id)
                val tmp = File(f.path + ".tmp")
                tmp.writeText(raw.toJson().toString())
                tmp.renameTo(f)
            } catch (_: Exception) {
            }
        }
        if (p.timezone == null) {
            raw.om?.let { s -> runCatching { OpenMeteo.parseForecast(s).timezone }.getOrNull() }?.let { p = p.copy(timezone = it) }
        }
        return p to combine(p, raw, prefs)
    }

    private const val BOM_OBS = "bomObs"
    private const val BOM_DAILY = "bomDaily"
    private const val BOM_HOURLY = "bomHourly"
    private const val BOM_WARN = "bomWarnings"
    private const val OM = "om"
    private const val AIR = "air"

    fun combine(place: Place, raw: Raw, prefs: WeatherPrefs): Weather =
        combine(place, raw, bomForecast = prefs.srcForecast == WeatherPrefs.BOM, bomNow = prefs.srcNow == WeatherPrefs.BOM)

    /** Puts the sources together. Pure, so it's tested with saved answers. */
    fun combine(place: Place, raw: Raw, bomForecast: Boolean, bomNow: Boolean): Weather {
        val om = raw.om?.let { runCatching { OpenMeteo.parseForecast(it) }.getOrNull() }
        val zone = runCatching { ZoneId.of(place.timezone ?: om?.timezone ?: "UTC") }.getOrDefault(ZoneId.systemDefault())
        val credits = ArrayList<String>()

        val omNow = om?.now
        val bomNow_ = if (bomNow) raw.bomObs?.let { runCatching { Bom.parseObservations(it, omNow?.isNight ?: false) }.getOrNull() } else null
        val now = when {
            bomNow_ != null && omNow != null -> bomNow_.copy(
                // BOM's station for what it measures, the models for the rest
                tempC = bomNow_.tempC ?: omNow.tempC,
                feelsC = bomNow_.feelsC ?: omNow.feelsC,
                humidity = bomNow_.humidity ?: omNow.humidity,
                windKmh = bomNow_.windKmh ?: omNow.windKmh,
                gustKmh = bomNow_.gustKmh ?: omNow.gustKmh,
                windFrom = bomNow_.windFrom ?: omNow.windFrom,
                windPoint = bomNow_.windPoint ?: omNow.windPoint,
                dewPointC = omNow.dewPointC,
                pressureHpa = omNow.pressureHpa,
                visibilityKm = omNow.visibilityKm,
                cloudPercent = omNow.cloudPercent,
                code = omNow.code,
                isNight = omNow.isNight,
            )
            bomNow_ != null -> bomNow_
            else -> omNow
        }
        if (bomNow_ != null) credits.add("Now: BOM ${bomNow_.station ?: "station"}") else if (omNow != null) credits.add("Now: Open-Meteo")

        val bomDays = if (bomForecast) raw.bomDaily?.let { runCatching { Bom.parseDaily(it, zone) }.getOrNull() }.orEmpty() else emptyList()
        val omDays = om?.days.orEmpty()
        fun omDay(date: Long) = omDays.firstOrNull { abs(it.date - date) < 13 * 3600_000L }
        val days = ArrayList<Day>()
        bomDays.forEach { b ->
            val m = omDay(b.date)
            days.add(
                b.copy(
                    minC = b.minC ?: m?.minC,
                    maxC = b.maxC ?: m?.maxC,
                    windKmh = m?.windKmh, windFrom = m?.windFrom,
                    humidityMin = m?.humidityMin, humidityMax = m?.humidityMax,
                    sunrise = b.sunrise ?: m?.sunrise, sunset = b.sunset ?: m?.sunset,
                    uvMax = b.uvMax ?: m?.uvMax,
                    code = if (b.code == Condition.UNKNOWN) m?.code ?: b.code else b.code,
                ),
            )
        }
        val lastBom = days.maxOfOrNull { it.date } ?: Long.MIN_VALUE
        days.addAll(omDays.filter { it.date > lastBom + 13 * 3600_000L })
        if (bomDays.isNotEmpty()) credits.add("Forecast: BOM") else if (omDays.isNotEmpty()) credits.add("Forecast: Open-Meteo")

        val bomHours = if (bomForecast) raw.bomHourly?.let { runCatching { Bom.parseHourly(it) }.getOrNull() }.orEmpty() else emptyList()
        val omHours = om?.hours.orEmpty()
        fun omHour(at: Long) = omHours.firstOrNull { abs(it.at - at) < 31 * 60_000L }
        val start = System.currentTimeMillis() - 3600_000L
        val hours = (if (bomHours.isNotEmpty()) bomHours.map { b ->
            val m = omHour(b.at)
            b.copy(
                feelsC = b.feelsC ?: m?.feelsC, humidity = b.humidity ?: m?.humidity, uv = b.uv ?: m?.uv,
                gustKmh = b.gustKmh ?: m?.gustKmh, windFrom = b.windFrom ?: m?.windFrom,
                code = if (b.code == Condition.UNKNOWN) m?.code ?: b.code else b.code,
            )
        } else omHours).filter { it.at >= start }.take(48)
        if (omHours.isNotEmpty()) credits.add("Hourly detail and next hour: Open-Meteo")

        val warnings = raw.bomWarnings?.let { runCatching { Bom.parseWarnings(it) }.getOrNull() }.orEmpty()
            .filter { (it.expires ?: Long.MAX_VALUE) > System.currentTimeMillis() }
            .sortedWith(compareBy({ if (it.level == "major") 0 else 1 }, { -(it.issued ?: 0) }))
        if (raw.bomWarnings != null) credits.add("Warnings and radar: BOM")

        val air = raw.air?.let { runCatching { OpenMeteo.parseAir(it) }.getOrNull() }
        if (air != null) credits.add("Air quality: Open-Meteo (CAMS)")

        return Weather(
            placeId = place.id,
            fetchedAt = raw.fetchedAt,
            now = now,
            hours = hours,
            days = days.sortedBy { it.date }.filter { it.date >= Instant.now().atZone(zone).toLocalDate().atStartOfDay(zone).toInstant().toEpochMilli() - 1 },
            nextHour = om?.nextHour.orEmpty(),
            warnings = warnings,
            air = air,
            credits = credits,
            problems = raw.problems,
        )
    }

    /** The full words of a warning (fetched when it's opened). */
    fun warningText(id: String): String? = Bom.parseWarningText(Bom.warning(id))
}
