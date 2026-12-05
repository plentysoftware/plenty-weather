package org.plentysoftware.weather

import org.json.JSONArray
import org.json.JSONObject
import java.time.Instant
import java.time.LocalDate
import java.time.ZoneId

/**
 * The Bureau of Meteorology, the same way BOM's own website and app get it (and Socket Weather, which this follows:
 * Apache-2.0, github.com/chris-horner/SocketWeather). Australia only. The phone asks BOM directly; nothing is kept
 * or passed on, which is what BOM's copyright notice allows (personal use).
 *
 * Parsing is kept apart from fetching so it can be tested with saved BOM answers.
 */
object Bom {
    private const val API = "https://api.weather.bom.gov.au/v1"
    const val RADAR_TILES = "https://radar-tiles.service.bom.gov.au/tiles"

    data class Found(val geohash: String, val name: String, val state: String, val postcode: String?)

    fun search(text: String): List<Found> = parseSearch(Net.get("$API/locations?search=${Net.enc(text)}"))

    /** The BOM place nearest a point: BOM's search takes "lat,lon"; if it ever doesn't, the point's own geohash. */
    fun nearest(lat: Double, lon: Double): Found? = try {
        nearestOrThrow(lat, lon)
    } catch (_: Exception) {
        null
    }

    /** [nearest], but a failed request throws (so the reason can be shown). */
    fun nearestOrThrow(lat: Double, lon: Double): Found? =
        search(String.format(java.util.Locale.US, "%.4f,%.4f", lat, lon)).firstOrNull()

    /** BOM wants 6-character geohashes for forecasts and observations (7 for searches). */
    private fun six(geohash: String) = geohash.take(6)

    fun observations(geohash: String) = Net.get("$API/locations/${six(geohash)}/observations")
    fun daily(geohash: String) = Net.get("$API/locations/${six(geohash)}/forecasts/daily")
    fun hourly(geohash: String) = Net.get("$API/locations/${six(geohash)}/forecasts/hourly")
    fun warnings(geohash: String) = Net.get("$API/locations/${six(geohash)}/warnings")
    fun warning(id: String) = Net.get("$API/warnings/${Net.enc(id)}")

    // ---------------------------------------------------------------- parsing

    fun parseSearch(json: String): List<Found> {
        val a = JSONObject(json).optJSONArray("data") ?: return emptyList()
        return (0 until a.length()).mapNotNull { i ->
            val o = a.optJSONObject(i) ?: return@mapNotNull null
            val g = o.optString("geohash").takeIf { it.isNotBlank() } ?: return@mapNotNull null
            Found(g, o.optString("name"), o.optString("state"), o.optString("postcode").takeIf { it.isNotBlank() && it != "null" })
        }
    }

    fun parseObservations(json: String, isNight: Boolean): Now? {
        val root = JSONObject(json)
        val d = root.optJSONObject("data") ?: return null
        val wind = d.optJSONObject("wind")
        val gust = d.optJSONObject("gust")
        val point = wind?.optStringOrNull("direction")
        val issued = root.optJSONObject("metadata")?.optStringOrNull("issue_time")?.let(::instant)
        return Now(
            tempC = d.optDoubleOrNull("temp"),
            feelsC = d.optDoubleOrNull("temp_feels_like"),
            humidity = d.optDoubleOrNull("humidity")?.toInt(),
            dewPointC = null,
            windKmh = wind?.optDoubleOrNull("speed_kilometre"),
            gustKmh = gust?.optDoubleOrNull("speed_kilometre"),
            windFrom = Geo.degrees(point),
            windPoint = point,
            pressureHpa = null,
            visibilityKm = null,
            rainSince9amMm = d.optDoubleOrNull("rain_since_9am"),
            cloudPercent = null,
            code = Condition.UNKNOWN,
            isNight = isNight,
            station = d.optJSONObject("station")?.optStringOrNull("name"),
            observedAt = issued,
        )
    }

    fun parseDaily(json: String, zone: ZoneId): List<Day> {
        val a = JSONObject(json).optJSONArray("data") ?: return emptyList()
        return (0 until a.length()).mapNotNull { i ->
            val o = a.optJSONObject(i) ?: return@mapNotNull null
            val at = o.optStringOrNull("date")?.let(::instant) ?: return@mapNotNull null
            val rain = o.optJSONObject("rain")
            val amount = rain?.optJSONObject("amount")
            val uv = o.optJSONObject("uv")
            val astro = o.optJSONObject("astronomical")
            // BOM's "date" is local midnight written in UTC
            val day = Instant.ofEpochMilli(at).atZone(zone).plusHours(1).toLocalDate()
            Day(
                date = midnight(day, zone),
                minC = o.optDoubleOrNull("temp_min"),
                maxC = o.optDoubleOrNull("temp_max"),
                rainChance = rain?.optDoubleOrNull("chance")?.toInt(),
                rainMinMm = amount?.optDoubleOrNull("min"),
                rainMaxMm = amount?.optDoubleOrNull("max"),
                uvMax = uv?.optDoubleOrNull("max_index"),
                windKmh = null,
                windFrom = null,
                humidityMin = null,
                humidityMax = null,
                sunrise = astro?.optStringOrNull("sunrise_time")?.let(::instant),
                sunset = astro?.optStringOrNull("sunset_time")?.let(::instant),
                code = Condition.fromBom(o.optStringOrNull("icon_descriptor")),
                short = o.optStringOrNull("short_text"),
                text = o.optStringOrNull("extended_text"),
                source = "BOM",
                sunProtectFrom = uv?.optStringOrNull("start_time")?.let(::instant),
                sunProtectTo = uv?.optStringOrNull("end_time")?.let(::instant),
                fireDanger = o.optStringOrNull("fire_danger"),
            )
        }
    }

    fun parseHourly(json: String): List<Hour> {
        val a = JSONObject(json).optJSONArray("data") ?: return emptyList()
        return (0 until a.length()).mapNotNull { i ->
            val o = a.optJSONObject(i) ?: return@mapNotNull null
            val at = o.optStringOrNull("time")?.let(::instant) ?: return@mapNotNull null
            val rain = o.optJSONObject("rain")
            val wind = o.optJSONObject("wind")
            val point = wind?.optStringOrNull("direction")
            Hour(
                at = at,
                tempC = o.optDoubleOrNull("temp"),
                feelsC = o.optDoubleOrNull("temp_feels_like"),
                rainChance = rain?.optDoubleOrNull("chance")?.toInt(),
                rainMm = rain?.optJSONObject("amount")?.let { it.optDoubleOrNull("max") ?: it.optDoubleOrNull("min") },
                windKmh = wind?.optDoubleOrNull("speed_kilometre"),
                gustKmh = wind?.optDoubleOrNull("gust_speed_kilometre"),
                windFrom = Geo.degrees(point),
                humidity = o.optDoubleOrNull("relative_humidity")?.toInt(),
                uv = o.optDoubleOrNull("uv"),
                code = Condition.fromBom(o.optStringOrNull("icon_descriptor")),
                isNight = o.optBoolean("is_night", false),
            )
        }
    }

    fun parseWarnings(json: String): List<Warning> {
        val a = JSONObject(json).optJSONArray("data") ?: return emptyList()
        return (0 until a.length()).mapNotNull { i ->
            val o = a.optJSONObject(i) ?: return@mapNotNull null
            val id = o.optStringOrNull("id") ?: return@mapNotNull null
            val type = o.optString("type")
            Warning(
                id = id,
                title = o.optString("title").ifBlank { o.optString("short_title") },
                short = o.optString("short_title").ifBlank { o.optString("title") },
                kind = kindOf(type, o.optString("title")),
                level = o.optString("warning_group_type").ifBlank { "minor" },
                issued = o.optStringOrNull("issue_time")?.let(::instant),
                expires = o.optStringOrNull("expiry_time")?.let(::instant),
                phase = o.optStringOrNull("phase"),
                area = o.optStringOrNull("state"),
            )
        }.filter { it.phase != "cancelled" }
    }

    /** The full text of one warning (BOM sends it as HTML): plain words, paragraphs kept. */
    fun parseWarningText(json: String): String? {
        val d = JSONObject(json).opt("data")
        val o = (d as? JSONObject) ?: (d as? JSONArray)?.optJSONObject(0) ?: return null
        val html = o.optStringOrNull("message") ?: return null
        return plain(html)
    }

    fun plain(html: String): String = html
        .replace(Regex("(?i)<br\\s*/?>"), "\n")
        .replace(Regex("(?i)</(p|div|h[1-6]|li|tr)>"), "\n")
        .replace(Regex("(?i)<li[^>]*>"), "• ")
        .replace(Regex("<[^>]+>"), "")
        .replace("&nbsp;", " ").replace("&amp;", "&").replace("&lt;", "<").replace("&gt;", ">").replace("&quot;", "\"").replace("&#39;", "'")
        .lines().map { it.trim() }
        .joinToString("\n")
        .replace(Regex("\n{3,}"), "\n\n")
        .trim()

    fun kindOf(type: String, title: String): String {
        val t = "$type $title".lowercase()
        return when {
            "cyclone" in t -> "cyclone"
            "thunderstorm" in t || "storm" in t -> "storm"
            "flood" in t -> "flood"
            "fire" in t -> "fire"
            "heat" in t -> "heat"
            "marine" in t || "surf" in t || "coastal" in t -> "marine"
            "wind" in t -> "wind"
            "frost" in t || "sheep" in t -> "cold"
            "tsunami" in t -> "tsunami"
            else -> "other"
        }
    }

    // ---------------------------------------------------------------- helpers

    fun instant(s: String): Long? = try {
        Instant.parse(s).toEpochMilli()
    } catch (_: Exception) {
        try {
            java.time.OffsetDateTime.parse(s).toInstant().toEpochMilli()
        } catch (_: Exception) {
            null
        }
    }

    fun midnight(day: LocalDate, zone: ZoneId) = day.atStartOfDay(zone).toInstant().toEpochMilli()
}

fun JSONObject.optDoubleOrNull(key: String): Double? =
    if (!has(key) || isNull(key)) null else when (val v = opt(key)) {
        is Number -> v.toDouble().takeIf { !it.isNaN() }
        is String -> v.toDoubleOrNull()
        else -> null
    }

fun JSONObject.optStringOrNull(key: String): String? =
    if (!has(key) || isNull(key)) null else optString(key).takeIf { it.isNotBlank() && it != "null" }
