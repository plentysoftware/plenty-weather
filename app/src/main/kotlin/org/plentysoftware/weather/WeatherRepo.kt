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

    fun isFresh(c: Context, place: Place) = (raw(c, place.id)?.fetchedAt ?: 0) > System.currentTimeMillis() - FRESH_MS

    /**
     * Fetches everything for [place] (away from the main thread), keeps it, and returns it put together. A source that
     * fails keeps its last answer. Also fills in the place's BOM geohash the first time (returned with the weather).
     */
    fun fetch(c: Context, place: Place): Pair<Place, Weather> {
        val prefs = WeatherPrefs(c)
        val old = raw(c, place.id)
        val problems = ArrayList<String>()
        var p = place
        val useBom = p.inAustralia && (prefs.srcForecast == WeatherPrefs.BOM || prefs.srcNow == WeatherPrefs.BOM || prefs.srcWarnings == WeatherPrefs.BOM)
        if (useBom && p.geohash == null) {
            Bom.nearest(p.lat, p.lon)?.let { f -> p = p.copy(geohash = f.geohash) }
            if (p.geohash == null) p = p.copy(geohash = Geo.geohash(p.lat, p.lon, 7))
        }
        fun <T> tryGet(what: String, keep: String?, get: () -> String): String? = try {
            get().also { s -> JSONObject(s) } // only keep answers that are real JSON
        } catch (e: Exception) {
            problems.add(what)
            keep
        }
        val gh = p.geohash
        val bomOn = useBom && gh != null
        val bomObs = if (bomOn && prefs.srcNow == WeatherPrefs.BOM) tryGet("BOM observations", old?.bomObs) { Bom.observations(gh!!) } else null
        val bomDaily = if (bomOn && prefs.srcForecast == WeatherPrefs.BOM) tryGet("BOM forecast", old?.bomDaily) { Bom.daily(gh!!) } else null
        val bomHourly = if (bomOn && prefs.srcForecast == WeatherPrefs.BOM) tryGet("BOM hourly", old?.bomHourly) { Bom.hourly(gh!!) } else null
        val bomWarnings = if (bomOn && prefs.srcWarnings == WeatherPrefs.BOM) tryGet("BOM warnings", old?.bomWarnings) { Bom.warnings(gh!!) } else null
        val e = prefs.openMeteo()
        val om = tryGet("Open-Meteo", old?.om) { Net.get(OpenMeteo.forecastUrl(e, p.lat, p.lon, prefs.model)) }
        val air = if (prefs.srcAir == WeatherPrefs.OM) tryGet("air quality", old?.air) { Net.get(OpenMeteo.airUrl(e, p.lat, p.lon)) } else null
        val raw = Raw(bomObs, bomDaily, bomHourly, bomWarnings, om, air, System.currentTimeMillis(), problems)
        // nothing at all came back: keep the old answers and their time, so "Updated" stays true
        val keep = if (problems.size >= 2 && om == old?.om && bomDaily == old?.bomDaily) (old ?: raw) else raw
        try {
            val f = file(c, p.id)
            val tmp = File(f.path + ".tmp")
            tmp.writeText(keep.toJson().toString())
            tmp.renameTo(f)
        } catch (_: Exception) {
        }
        if (p.timezone == null) {
            om?.let { s -> runCatching { OpenMeteo.parseForecast(s).timezone }.getOrNull() }?.let { p = p.copy(timezone = it) }
        }
        return p to combine(p, Raw(keep.bomObs, keep.bomDaily, keep.bomHourly, keep.bomWarnings, keep.om, keep.air, keep.fetchedAt, problems), prefs)
    }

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
