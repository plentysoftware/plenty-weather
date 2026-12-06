package org.plentysoftware.weather

import okhttp3.OkHttpClient
import okhttp3.Request
import java.net.URLDecoder
import java.util.concurrent.TimeUnit
import kotlin.math.abs

/**
 * A place out of a map link or pasted text (0.2.0: every common map app). Most links carry the spot in the link
 * itself and are read here on the phone, without asking anyone:
 *
 *  - coordinates: "-19.26, 146.82", "19.26 S 146.82 E", "-19.26 146.82"
 *  - geo: links (Android's own, Plenty Maps, CoMaps, Organic Maps, OsmAnd, any app's Share › location)
 *  - Google Maps (the pin's own point, @lat,lon, ?q=, ?query=, ?ll=, /dir/, /search/), Apple Maps (?ll=, ?q=,
 *    ?coordinate=, ?sll=, ?daddr=), OpenStreetMap (#map=, mlat/mlon, osm.org/go short links), Waze (ll=, to=ll.,
 *    ul/h short links), HERE WeGo, Bing Maps (cp=), OsmAnd, Organic Maps and CoMaps (ge0 links, omaps.app, comaps.at)
 *
 * Short links (maps.app.goo.gl, goo.gl/maps, maps.apple/p, apple.co) hide the spot: the phone has to open the link
 * once to see where it goes ([needsLookup], [lookUp]). That's a request to Google or Apple, so it's only made after
 * you say yes.
 */
object MapLinks {
    private const val NUM_LAT = """(-?\d{1,2}(?:\.\d+)?)"""
    private const val NUM_LON = """(-?\d{1,3}(?:\.\d+)?)"""
    private const val SEP = """\s*(?:,|%2C|%2c|\s)\s*"""

    /** Patterns, most precise first: (pattern, lat group, lon group). */
    private val patterns: List<Regex> = listOf(
        // Google's own pin: ...!3d-19.26!4d146.82
        Regex("""!3d$NUM_LAT!4d$NUM_LON"""),
        // geo:0,0?q=-19.25,146.79(Name) then geo:-19.25,146.79
        Regex("""geo:0,0\?q=$NUM_LAT$SEP$NUM_LON"""),
        Regex("""geo:$NUM_LAT,$NUM_LON"""),
        // Apple's newer links: coordinate=-19.25,146.79
        Regex("""[?&]coordinate=$NUM_LAT$SEP$NUM_LON"""),
        // Waze: to=ll.-19.25%2C146.79 and ll=-19.25,146.79
        Regex("""ll\.$NUM_LAT$SEP$NUM_LON"""),
        // OpenStreetMap: mlat=..&mlon=..
        Regex("""mlat=$NUM_LAT&(?:amp;)?mlon=$NUM_LON"""),
        // q, ll, query, center, daddr, destination, sll, saddr, pin (OsmAnd), map= (HERE: map=lat,lon,zoom)
        Regex("""[?&#](?:q|ll|query|center|daddr|destination|sll|saddr|map|pin)=(?:loc:)?$NUM_LAT$SEP$NUM_LON"""),
        Regex("""[?&]cp=$NUM_LAT~$NUM_LON"""),
        // OpenStreetMap and many others: #map=15/-19.25/146.79
        Regex("""map=\d{1,2}(?:\.\d+)?/$NUM_LAT/$NUM_LON"""),
        // OsmAnd: ?lat=..&lon=..
        Regex("""[?&]lat=$NUM_LAT&(?:amp;)?(?:lon|lng)=$NUM_LON"""),
        // Google: /@-19.25,146.79,15z and /dir//-19.25,146.79 and /search/-19.25,+146.79 and /place/-19.25,146.79
        Regex("""@$NUM_LAT,$NUM_LON"""),
        Regex("""/(?:dir|search|place)/(?:[^/]*/)?$NUM_LAT,\s*\+?$NUM_LON"""),
        // HERE share links: share.here.com/l/-19.25,146.79
        Regex("""here\.com/l/$NUM_LAT,$NUM_LON"""),
    )

    /** The spot in [text], or null. Never asks the internet. */
    fun parse(text: String): Pair<Double, Double>? {
        val raw = text.trim()
        if (raw.isEmpty()) return null
        val t = decode(raw)
        for (p in patterns) {
            for (m in p.findAll(t)) {
                val lat = m.groupValues[1].toDoubleOrNull() ?: continue
                val lon = m.groupValues[2].toDoubleOrNull() ?: continue
                if (Geo.valid(lat, lon)) return lat to lon
            }
        }
        osmShort(t)?.let { return it }
        ge0(t)?.let { return it }
        wazeShort(t)?.let { return it }
        return plain(t)
    }

    /** Plain coordinates: "-19.26, 146.82", "-19.26 146.82", "19.26 S, 146.82 E", "19.26°S 146.82°E". */
    private fun plain(t: String): Pair<Double, Double>? {
        Regex("""^$NUM_LAT\s*[, ]\s*$NUM_LON$""").find(t)?.let { m ->
            val lat = m.groupValues[1].toDouble()
            val lon = m.groupValues[2].toDouble()
            if (Geo.valid(lat, lon)) return lat to lon
        }
        Regex("""^(\d{1,2}(?:\.\d+)?)\s*°?\s*([NSns])[,\s]+(\d{1,3}(?:\.\d+)?)\s*°?\s*([EWew])$""").find(t)?.let { m ->
            val lat = m.groupValues[1].toDouble() * if (m.groupValues[2].equals("S", true)) -1 else 1
            val lon = m.groupValues[3].toDouble() * if (m.groupValues[4].equals("W", true)) -1 else 1
            if (Geo.valid(lat, lon)) return lat to lon
        }
        return null
    }

    private fun decode(s: String): String = try {
        // %2C and friends, but a literal "+" in a Google /search/-19.25,+146.79 path must stay readable too
        URLDecoder.decode(s.replace("+", "%2B"), "UTF-8").replace(" ", " ")
    } catch (_: Exception) {
        s
    }

    // ---------------------------------------------------------------- short links read on the phone

    private const val OSM_CHARS = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789_~"

    /** OpenStreetMap's short links (osm.org/go/xyz, openstreetmap.org/go/xyz): the spot is in the code. */
    fun osmShort(t: String): Pair<Double, Double>? {
        val code = Regex("""(?:osm\.org|openstreetmap\.org)/go/([A-Za-z0-9_~@-]+)""").find(t)?.groupValues?.get(1) ?: return null
        var x = 0L
        var y = 0L
        var z = 0
        for (c in code) {
            var v = OSM_CHARS.indexOf(if (c == '@') '~' else c)
            if (v < 0) continue
            repeat(3) {
                x = x shl 1; if (v and 32 != 0) x = x or 1; v = v shl 1
                y = y shl 1; if (v and 32 != 0) y = y or 1; v = v shl 1
            }
            z += 3
        }
        if (z == 0 || z > 32) return null
        x = x shl (32 - z)
        y = y shl (32 - z)
        val lon = x * 360.0 / 4294967296.0 - 180.0
        val lat = y * 180.0 / 4294967296.0 - 90.0
        return if (Geo.valid(lat, lon)) lat to lon else null
    }

    private const val GE0_CHARS = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_"

    /**
     * Organic Maps and CoMaps share links: ge0://ZCCCCCCCCC/Name, https://omaps.app/ZCCCCCCCCC/Name and CoMaps'
     * own (comaps.at, comaps.app). One character for the zoom, then 9 for the spot.
     */
    fun ge0(t: String): Pair<Double, Double>? {
        val code = Regex("""(?:ge0://|omaps\.app/|comaps\.at/|comaps\.app/|ge0\.me/)([A-Za-z0-9_-]{10})(?:[/?#]|$)""").find(t)?.groupValues?.get(1) ?: return null
        val bits = 30
        var lat = 0L
        var lon = 0L
        var shift = bits - 3
        for (c in code.substring(1, 10)) {
            val a = GE0_CHARS.indexOf(c)
            if (a < 0) return null
            val la = (((a shr 5) and 1) shl 2) or (((a shr 3) and 1) shl 1) or ((a shr 1) and 1)
            val lo = (((a shr 4) and 1) shl 2) or (((a shr 2) and 1) shl 1) or (a and 1)
            lat = lat or (la.toLong() shl shift)
            lon = lon or (lo.toLong() shl shift)
            shift -= 3
        }
        val middle = 1L shl (3 * (10 - 9) - 1)
        lat += middle
        lon += middle
        val max = (1L shl bits) - 1
        val dLat = lat.toDouble() / max * 180 - 90
        val dLon = lon.toDouble() / (max + 1.0) * 360.0 - 180
        return if (Geo.valid(dLat, dLon)) dLat to dLon else null
    }

    /** Waze's short links: waze.com/ul/h + a geohash of the spot. */
    fun wazeShort(t: String): Pair<Double, Double>? {
        val gh = Regex("""waze\.com/ul/h([0-9bcdefghjkmnpqrstuvwxyz]{5,12})""").find(t)?.groupValues?.get(1) ?: return null
        return Geo.decodeGeohash(gh).takeIf { Geo.valid(it.first, it.second) }
    }

    // ---------------------------------------------------------------- short links that need a look online

    /** Who a short link belongs to ("Google", "Apple"), if it's one that hides the spot. */
    fun needsLookup(text: String): String? {
        if (parse(text) != null) return null
        val t = text.trim().lowercase()
        return when {
            Regex("""https?://(maps\.app\.goo\.gl|goo\.gl/maps|g\.co/kgs|maps\.google\.[a-z.]+/\?cid|share\.google)/""").containsMatchIn(t) -> "Google"
            Regex("""https?://(maps\.apple/p/|maps\.apple\.com/p/|apple\.co/|maps\.apple\.com/\?.*(address|auid|place-id))""").containsMatchIn(t) -> "Apple"
            Regex("""https?://(bit\.ly|tinyurl\.com|t\.co)/""").containsMatchIn(t) -> "the link's owner"
            else -> null
        }
    }

    /** The first link in some shared text ("Aitkenvale https://maps.app.goo.gl/abc"). */
    fun firstLink(text: String): String? = Regex("""https?://[^\s<>"]+""").find(text)?.value

    /**
     * Opens a short link to see where it goes: follows its redirects one by one (up to 6, https only, nothing sent but
     * the link), and reads the spot out of the address it ends at, or out of the page if the address doesn't say.
     * Call away from the main thread, and only after the person said yes.
     */
    fun lookUp(link: String): Pair<Double, Double>? {
        var url = link.trim()
        if (!url.startsWith("https://")) url = url.replaceFirst("http://", "https://")
        val client = OkHttpClient.Builder()
            .followRedirects(false).followSslRedirects(false)
            .connectTimeout(6, TimeUnit.SECONDS).callTimeout(12, TimeUnit.SECONDS)
            .fastFallback(true)
            .build()
        repeat(6) {
            parse(url)?.let { return it }
            if (!url.startsWith("https://")) return null
            // a short link may only lead out to the internet, never to something on your own network
            val host = runCatching { java.net.URI(url).host }.getOrNull() ?: return null
            if (org.plentysoftware.PlentyNet.isLocal(host)) return null
            val req = Request.Builder().url(url)
                // a plain browser's request: some links only redirect for a browser
                .header("User-Agent", "Mozilla/5.0 (Linux; Android 14) PlentyWeather")
                .header("Accept", "text/html")
                .build()
            client.newCall(req).execute().use { res ->
                val next = res.header("Location")
                if (res.isRedirect && next != null) {
                    url = res.request.url.resolve(next)?.toString() ?: return null
                } else {
                    val page = res.body.source().let { src -> src.request(256 * 1024); src.buffer.clone().readUtf8() }
                    return fromPage(page) ?: parse(res.request.url.toString())
                }
            }
        }
        return parse(url)
    }

    /** A spot written in a map page: its meta tags or the first precise coordinates in it. */
    fun fromPage(html: String): Pair<Double, Double>? {
        val t = decode(html.replace("&amp;", "&"))
        Regex("""(?:place:location:latitude|og:latitude)"\s+content="$NUM_LAT"[\s\S]{0,200}?(?:longitude)"\s+content="$NUM_LON"""").find(t)?.let { m ->
            val lat = m.groupValues[1].toDouble()
            val lon = m.groupValues[2].toDouble()
            if (Geo.valid(lat, lon)) return lat to lon
        }
        for (p in listOf(Regex("""!3d$NUM_LAT!4d$NUM_LON"""), Regex("""center=$NUM_LAT$SEP$NUM_LON"""), Regex("""@$NUM_LAT,$NUM_LON"""), Regex("""[?&]coordinate=$NUM_LAT$SEP$NUM_LON"""), Regex("""[?&]ll=$NUM_LAT$SEP$NUM_LON"""))) {
            p.findAll(t).forEach { m ->
                val lat = m.groupValues[1].toDoubleOrNull()
                val lon = m.groupValues[2].toDoubleOrNull()
                // a real spot has decimals: "@2,3" in some script is not a place
                if (lat != null && lon != null && Geo.valid(lat, lon) && m.groupValues[1].contains('.') && abs(lat) + abs(lon) > 0.5) return lat to lon
            }
        }
        return null
    }

    /**
     * A name in a shared place, if there is one: "geo:...(Home)", Google's /place/Palm+Island/, Apple's q= or name=,
     * or the words shared before the link ("Hinchinbrook https://...").
     */
    fun label(text: String): String? {
        val t = decode(text)
        Regex("""\(([^)]{1,60})\)""").find(t)?.groupValues?.get(1)?.trim()?.takeIf { it.isNotEmpty() }?.let { return it }
        Regex("""/maps/place/([^/@?]{2,60})""").find(text)?.groupValues?.get(1)
            ?.let { decode(it.replace("+", " ")).trim() }?.takeIf { it.isNotEmpty() && parse(it) == null }?.let { return it }
        Regex("""maps\.apple\.com/[^\s]*[?&](?:q|name)=([^&#\s]{2,80})""").find(text)?.groupValues?.get(1)
            ?.let { decode(it.replace("+", " ")).trim() }?.takeIf { it.isNotEmpty() && parse(it) == null && !it.equals("Dropped Pin", true) }?.let { return it }
        val before = text.substringBefore("http").trim().lines().firstOrNull()?.trim()
        return before?.takeIf { it.length in 2..60 && parse(it) == null }
    }
}
