package org.plentysoftware.weather

import java.util.Locale
import kotlin.math.abs

/** Small location sums: BOM's geohashes, "is this in Australia", and reading a place out of a link or text. */
object Geo {
    private const val BASE32 = "0123456789bcdefghjkmnpqrstuvwxyz"

    /** A geohash of [length] characters (BOM's location ids are geohashes; 6 is about 1.2 km by 0.6 km). */
    fun geohash(lat: Double, lon: Double, length: Int = 7): String {
        var latMin = -90.0
        var latMax = 90.0
        var lonMin = -180.0
        var lonMax = 180.0
        val out = StringBuilder()
        var even = true
        var bit = 0
        var ch = 0
        while (out.length < length) {
            if (even) {
                val mid = (lonMin + lonMax) / 2
                if (lon >= mid) {
                    ch = ch or (16 shr bit); lonMin = mid
                } else lonMax = mid
            } else {
                val mid = (latMin + latMax) / 2
                if (lat >= mid) {
                    ch = ch or (16 shr bit); latMin = mid
                } else latMax = mid
            }
            even = !even
            if (bit < 4) bit++ else {
                out.append(BASE32[ch]); bit = 0; ch = 0
            }
        }
        return out.toString()
    }

    /** Mainland Australia, Tasmania and the near islands BOM forecasts for (a box, generous at the edges). */
    fun inAustralia(lat: Double, lon: Double) = lat in -44.5..-9.0 && lon in 112.0..154.5

    /**
     * A place from text someone pasted: "-19.26, 146.82", a geo: link, or a map link (OpenStreetMap, Google Maps,
     * Apple Maps, Plenty Maps, Organic Maps / CoMaps "ge0" links are not decoded). Null if no place is in it.
     */
    fun parse(text: String): Pair<Double, Double>? {
        val t = text.trim()
        val patterns = listOf(
            // geo:-19.25,146.79 and geo:0,0?q=-19.25,146.79(Name)
            Regex("""geo:0,0\?q=(-?\d{1,2}(?:\.\d+)?),\s*(-?\d{1,3}(?:\.\d+)?)"""),
            Regex("""geo:(-?\d{1,2}(?:\.\d+)?),\s*(-?\d{1,3}(?:\.\d+)?)"""),
            // Google Maps: @-19.25,146.79,15z  ?q=-19.25,146.79  ll=  query=
            Regex("""@(-?\d{1,2}\.\d+),(-?\d{1,3}\.\d+)"""),
            Regex("""[?&](?:q|ll|query|center|daddr|sll)=(-?\d{1,2}\.\d+)(?:,|%2C)\s*(-?\d{1,3}\.\d+)"""),
            // OpenStreetMap: #map=15/-19.25/146.79 and ?mlat=..&mlon=..
            Regex("""map=\d+/(-?\d{1,2}\.\d+)/(-?\d{1,3}\.\d+)"""),
            Regex("""mlat=(-?\d{1,2}\.\d+)&mlon=(-?\d{1,3}\.\d+)"""),
            // plain "-19.26, 146.82" (also with a space only)
            Regex("""^(-?\d{1,2}(?:\.\d+)?)\s*[, ]\s*(-?\d{1,3}(?:\.\d+)?)$"""),
        )
        for (p in patterns) {
            val m = p.find(t) ?: continue
            val lat = m.groupValues[1].toDoubleOrNull() ?: continue
            val lon = m.groupValues[2].toDoubleOrNull() ?: continue
            if (valid(lat, lon)) return lat to lon
        }
        return null
    }

    fun valid(lat: Double, lon: Double) = abs(lat) <= 90 && abs(lon) <= 180 && !(lat == 0.0 && lon == 0.0)

    /** "19.26° S, 146.82° E" */
    fun describe(lat: Double, lon: Double) = String.format(
        Locale.US, "%.2f° %s, %.2f° %s", abs(lat), if (lat < 0) "S" else "N", abs(lon), if (lon < 0) "W" else "E",
    )

    /** Rough distance in km (good enough for "nearest" and "moved far enough to look again"). */
    fun km(lat1: Double, lon1: Double, lat2: Double, lon2: Double): Double {
        val r = 6371.0
        val dLat = Math.toRadians(lat2 - lat1)
        val dLon = Math.toRadians(lon2 - lon1)
        val a = Math.sin(dLat / 2) * Math.sin(dLat / 2) +
            Math.cos(Math.toRadians(lat1)) * Math.cos(Math.toRadians(lat2)) * Math.sin(dLon / 2) * Math.sin(dLon / 2)
        return 2 * r * Math.atan2(Math.sqrt(a), Math.sqrt(1 - a))
    }

    private val points = listOf("N", "NNE", "NE", "ENE", "E", "ESE", "SE", "SSE", "S", "SSW", "SW", "WSW", "W", "WNW", "NW", "NNW")

    /** 112° → "ESE" */
    fun compass(degrees: Double): String = points[(((degrees % 360 + 360) % 360) / 22.5 + 0.5).toInt() % 16]

    /** "ESE" → 112.5 */
    fun degrees(point: String?): Double? = points.indexOf(point?.uppercase()?.trim()).takeIf { it >= 0 }?.let { it * 22.5 }
}
