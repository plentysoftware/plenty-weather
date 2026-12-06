package org.plentysoftware.weather

import android.content.Context
import android.graphics.Bitmap
import android.graphics.BitmapFactory
import android.graphics.Canvas
import android.graphics.Paint
import java.io.File
import java.time.LocalDateTime
import java.time.ZoneOffset
import java.time.format.DateTimeFormatter
import kotlin.math.cos
import kotlin.math.sin

/**
 * BOM's own radar pictures (0.2.0). BOM's new website draws its radar with a mapping company's service that needs
 * BOM's own private key, and the old radar tiles 0.1.0 used were switched off, so Weather now shows the pictures
 * BOM publishes for everyone: each radar's 64, 128, 256 and 512 km views, a new picture every 5 to 10 minutes,
 * drawn on BOM's own background, topography, towns and range rings. Everything comes from BOM; nothing comes from a
 * mapping company.
 *
 * Which radars there are, where they are and the exact corners of each picture come from BOM's coordinate files
 * (radar_transparencies/coordinates), kept with the app in assets/bom_radars.tsv.
 */
object RadarFeed {
    /** One of a radar's views: its range in km, BOM's product number (1 = 512 km ... 4 = 64 km) and its corners. */
    data class View(val res: Int, val km: Int, val corners: List<Pair<Double, Double>>)

    data class Radar(val id: String, val name: String, val lat: Double, val lon: Double, val views: List<View>) {
        fun product(res: Int) = "IDR$id$res"
        fun view(km: Int) = views.firstOrNull { it.km == km }
    }

    /** A picture: BOM's file name and when it was taken (UTC, ms). */
    data class Frame(val name: String, val at: Long)

    val KM = mapOf(1 to 512, 2 to 256, 3 to 128, 4 to 64)

    @Volatile
    private var radars: List<Radar>? = null

    fun all(c: Context): List<Radar> = radars ?: synchronized(this) {
        radars ?: parse(c.assets.open("bom_radars.tsv").bufferedReader().readText()).also { radars = it }
    }

    /** assets/bom_radars.tsv: id, res, name, centre lat, centre lon, then the four corners (lat, lon) 0..3. */
    fun parse(tsv: String): List<Radar> {
        val rows = tsv.lines().filter { it.isNotBlank() && !it.startsWith("#") }.mapNotNull { line ->
            val f = line.split('\t')
            if (f.size < 13) return@mapNotNull null
            val res = f[1].toIntOrNull() ?: return@mapNotNull null
            val nums = f.drop(3).map { it.toDoubleOrNull() ?: return@mapNotNull null }
            Triple(f[0] to f[2], nums[0] to nums[1], View(res, KM[res] ?: return@mapNotNull null, (0 until 4).map { i -> nums[2 + i * 2] to nums[3 + i * 2] }))
        }
        return rows.groupBy { it.first.first }.map { (id, list) ->
            val first = list.first()
            Radar(id, first.first.second, first.second.first, first.second.second, list.map { it.third }.sortedBy { it.km })
        }
    }

    /** The radars nearest a point (closest first), with their distance in km. */
    fun nearest(c: Context, lat: Double, lon: Double, count: Int = 6): List<Pair<Radar, Double>> =
        all(c).map { it to Geo.km(lat, lon, it.lat, it.lon) }.sortedBy { it.second }.take(count)

    /** The radar to show for a place: the one picked for it, else the nearest that covers it (512 km at most). */
    fun forPlace(c: Context, place: Place): Radar? {
        val picked = RadarPrefs.radarFor(c, place.id)?.let { id -> all(c).firstOrNull { it.id == id } }
        return picked ?: nearest(c, place.lat, place.lon, 1).firstOrNull()?.takeIf { it.second < 600 }?.first
    }

    // ---------------------------------------------------------------- pictures

    private val STAMP = DateTimeFormatter.ofPattern("yyyyMMddHHmm")

    /** When a picture was taken, from its name ("IDR1063.T.202612051340.png"). */
    fun timeOf(name: String): Long? = Regex("""\.T\.(\d{12})\.png$""").find(name)?.groupValues?.get(1)?.let {
        runCatching { LocalDateTime.parse(it, STAMP).toInstant(ZoneOffset.UTC).toEpochMilli() }.getOrNull()
    }

    /** The newest pictures from the last [minutes] (oldest first), from a folder listing. */
    fun frames(names: List<String>, product: String, now: Long = System.currentTimeMillis(), minutes: Int = 60, max: Int = 12): List<Frame> =
        names.filter { it.startsWith("$product.T.") }
            .mapNotNull { n -> timeOf(n)?.let { Frame(n, it) } }
            .sortedBy { it.at }
            .let { all -> all.filter { it.at >= now - minutes * 60_000L }.ifEmpty { all.takeLast(1) } }
            .takeLast(max)

    private fun dir(c: Context, sub: String) = File(c.cacheDir, "radar/$sub").apply { mkdirs() }

    /** BOM's background layers for a view, in drawing order: under the rain, then over it. */
    val UNDER = listOf("background", "topography")
    val OVER = listOf("locations", "range")

    /**
     * Fetches a view's pictures from the last hour and BOM's layers for it (layers are kept for 30 days, pictures
     * for 3 hours, so going back to the radar is quick). Call away from the main thread. [progress]: (done, total).
     */
    fun load(c: Context, radar: Radar, res: Int, progress: (Int, Int) -> Unit = { _, _ -> }): Loaded {
        val product = radar.product(res)
        val layerDir = dir(c, "layers")
        val frameDir = dir(c, "frames")
        tidy(layerDir, 30L * 24 * 3600_000)
        tidy(frameDir, 3L * 3600_000)
        BomFtp.open().use { ftp ->
            ftp.cd(BomFtp.RADAR_DIR)
            val frames = frames(ftp.list("$product.T.*"), product)
            if (frames.isEmpty()) return Loaded(radar, res, emptyList(), emptyMap())
            val layers = (UNDER + OVER).map { "$product.$it.png" }
            val total = frames.size + layers.count { !File(layerDir, it).exists() }
            var done = 0
            progress(done, total)
            // newest first, so the latest picture can show while the rest arrive
            frames.reversed().forEach { f ->
                val file = File(frameDir, f.name)
                if (!file.exists() || file.length() == 0L) save(file, ftp.get(f.name))
                progress(++done, total)
            }
            ftp.cd(BomFtp.LAYERS_DIR)
            layers.forEach { n ->
                val file = File(layerDir, n)
                if (!file.exists() || file.length() == 0L) {
                    // a layer BOM doesn't have for this view (some have no topography) is left out
                    runCatching { save(file, ftp.get(n)) }
                    progress(++done, total)
                }
            }
            return Loaded(radar, res, frames.map { it to File(frameDir, it.name) }, layers.associateWith { File(layerDir, it) }.filterValues { it.exists() && it.length() > 0 })
        }
    }

    class Loaded(val radar: Radar, val res: Int, val frames: List<Pair<Frame, File>>, val layers: Map<String, File>) {
        /** BOM's layers drawn into one picture (under and over the rain), made once per view. */
        fun base(under: Boolean): Bitmap? {
            val names = (if (under) UNDER else OVER).map { "${radar.product(res)}.$it.png" }
            val bitmaps = names.mapNotNull { layers[it] }.mapNotNull { BitmapFactory.decodeFile(it.path) }
            if (bitmaps.isEmpty()) return null
            val out = Bitmap.createBitmap(bitmaps[0].width, bitmaps[0].height, Bitmap.Config.ARGB_8888)
            val canvas = Canvas(out)
            val paint = Paint(Paint.FILTER_BITMAP_FLAG)
            bitmaps.forEach { canvas.drawBitmap(it, null, android.graphics.Rect(0, 0, out.width, out.height), paint) }
            return out
        }
    }

    private fun save(file: File, bytes: ByteArray) {
        // only real pictures are kept
        if (bytes.size < 8 || bytes[1] != 'P'.code.toByte() || bytes[2] != 'N'.code.toByte() || bytes[3] != 'G'.code.toByte()) return
        val tmp = File(file.path + ".tmp")
        tmp.writeBytes(bytes)
        tmp.renameTo(file)
    }

    private fun tidy(dir: File, maxAge: Long) {
        val cut = System.currentTimeMillis() - maxAge
        dir.listFiles()?.forEach { if (it.lastModified() < cut) it.delete() }
    }

    // ---------------------------------------------------------------- where a point is on a picture

    /**
     * Where a point falls on one of a radar's pictures, as fractions across (0 left, 1 right) and down (0 top,
     * 1 bottom), or null if it's off the picture. BOM's pictures are gnomonic, centred on the radar; their corners
     * (from BOM's coordinate files) are 0 bottom-left, 1 top-left, 2 top-right, 3 bottom-right.
     */
    fun position(radar: Radar, view: View, lat: Double, lon: Double): Pair<Double, Double>? {
        val p = gnomonic(radar.lat, radar.lon, lat, lon) ?: return null
        val cs = view.corners.map { (la, lo) -> gnomonic(radar.lat, radar.lon, la, lo) ?: return null }
        val left = (cs[0].first + cs[1].first) / 2
        val right = (cs[2].first + cs[3].first) / 2
        val top = (cs[1].second + cs[2].second) / 2
        val bottom = (cs[0].second + cs[3].second) / 2
        val x = (p.first - left) / (right - left)
        val y = (top - p.second) / (top - bottom)
        return if (x in 0.0..1.0 && y in 0.0..1.0) x to y else null
    }

    /** The gnomonic projection of a point, centred on (lat0, lon0); null on the far side of the earth. */
    fun gnomonic(lat0: Double, lon0: Double, lat: Double, lon: Double): Pair<Double, Double>? {
        val p0 = Math.toRadians(lat0)
        val l0 = Math.toRadians(lon0)
        val p = Math.toRadians(lat)
        val l = Math.toRadians(lon)
        val cosC = sin(p0) * sin(p) + cos(p0) * cos(p) * cos(l - l0)
        if (cosC <= 0) return null
        val x = cos(p) * sin(l - l0) / cosC
        val y = (cos(p0) * sin(p) - sin(p0) * cos(p) * cos(l - l0)) / cosC
        return x to y
    }
}

/** Which radar and range each place shows (picked on the Radar screen), kept on the phone. */
object RadarPrefs {
    const val FILE = "plenty_weather_radar"
    private fun p(c: Context) = c.getSharedPreferences(FILE, Context.MODE_PRIVATE)
    fun radarFor(c: Context, placeId: String): String? = p(c).getString("radar_$placeId", null)
    fun setRadar(c: Context, placeId: String, id: String?) = p(c).edit().apply { if (id == null) remove("radar_$placeId") else putString("radar_$placeId", id) }.apply()
    fun km(c: Context) = p(c).getInt("km", 128).takeIf { it in RANGES } ?: 128
    val RANGES = listOf(64, 128, 256, 512)
    fun setKm(c: Context, km: Int) = p(c).edit().putInt("km", km).apply()
}
