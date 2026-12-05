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

    /** A place from text someone pasted: coordinates, a geo: link or a map link from any common map app ([MapLinks]). */
    fun parse(text: String): Pair<Double, Double>? = MapLinks.parse(text)

    /** The middle of a geohash (BOM's place ids, Waze short links). */
    fun decodeGeohash(g: String): Pair<Double, Double> {
        var latR = -90.0 to 90.0
        var lonR = -180.0 to 180.0
        var even = true
        g.lowercase().forEach { ch ->
            val v = BASE32.indexOf(ch).coerceAtLeast(0)
            for (b in 4 downTo 0) {
                val bit = (v shr b) and 1
                if (even) {
                    val m = (lonR.first + lonR.second) / 2
                    lonR = if (bit == 1) m to lonR.second else lonR.first to m
                } else {
                    val m = (latR.first + latR.second) / 2
                    latR = if (bit == 1) m to latR.second else latR.first to m
                }
                even = !even
            }
        }
        return (latR.first + latR.second) / 2 to (lonR.first + lonR.second) / 2
    }

    fun valid(lat: Double, lon: Double) = abs(lat) <= 90 && abs(lon) <= 180 && !(lat == 0.0 && lon == 0.0)

    /** "19.31° S, 146.73° E" */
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
