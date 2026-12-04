package org.plentysoftware.weather

import android.annotation.SuppressLint
import android.content.Context
import android.graphics.Color
import android.graphics.drawable.GradientDrawable
import android.os.Handler
import android.os.Looper
import android.view.Gravity
import android.view.View
import android.view.ViewGroup
import android.widget.FrameLayout
import android.widget.ImageView
import android.widget.LinearLayout
import android.widget.SeekBar
import android.widget.TextView
import org.fossify.commons.extensions.getProperTextColor
import org.osmdroid.config.Configuration
import org.osmdroid.tileprovider.MapTileProviderBasic
import org.osmdroid.tileprovider.tilesource.OnlineTileSourceBase
import org.osmdroid.tileprovider.tilesource.TileSourceFactory
import org.osmdroid.tileprovider.tilesource.TileSourcePolicy
import org.osmdroid.util.GeoPoint
import org.osmdroid.util.MapTileIndex
import org.osmdroid.views.CustomZoomButtonsController
import org.osmdroid.views.MapView
import org.osmdroid.views.overlay.Marker
import org.osmdroid.views.overlay.TilesOverlay
import org.plentysoftware.theme.PlentyTheme
import org.plentysoftware.ui.PlentyUi
import java.time.ZoneOffset
import java.time.ZonedDateTime
import java.time.format.DateTimeFormatter
import java.util.TimeZone

/**
 * The rain radar: BOM's own radar pictures, the same tiles BOM's website shows, over an OpenStreetMap map, for the
 * last hour in 10-minute frames. Our controls sit on top: play, the timeline, the colour key and the range.
 * The radar idea and BOM's tile address come from Socket Weather (Apache-2.0).
 */
@SuppressLint("ClickableViewAccessibility")
class RadarPanel(private val context: Context) {
    private val map: MapView
    val view: FrameLayout = FrameLayout(context)
    private val overlays = ArrayList<TilesOverlay>()
    private var frames: List<Pair<String, Long>> = emptyList()
    private var frame = 0
    private var playing = true
    private val handler = Handler(Looper.getMainLooper())
    private lateinit var timeLabel: TextView
    private lateinit var seek: SeekBar
    private lateinit var play: ImageView
    private var zone: TimeZone = TimeZone.getDefault()
    private var place: Place? = null
    private var marker: Marker? = null
    private val card = PlentyUi.cardColor(context)
    private val text = context.getProperTextColor()
    private fun dp(v: Int) = PlentyUi.dp(context, v)

    init {
        Configuration.getInstance().apply {
            userAgentValue = Net.userAgent
            // map tiles are kept a while so the map isn't fetched again every time
            osmdroidBasePath = context.cacheDir.resolve("osm").apply { mkdirs() }
            osmdroidTileCache = context.cacheDir.resolve("osm/tiles").apply { mkdirs() }
        }
        map = MapView(context).apply {
            setTileSource(TileSourceFactory.MAPNIK)
            setMultiTouchControls(true)
            zoomController.setVisibility(CustomZoomButtonsController.Visibility.NEVER)
            minZoomLevel = 3.0
            maxZoomLevel = 10.0
            isTilesScaledToDpi = true
            contentDescription = "Rain radar map from the Bureau of Meteorology"
        }
        view.addView(map, FrameLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT))
        view.addView(header(), FrameLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT, Gravity.TOP).apply { setMargins(dp(12), dp(12), dp(12), 0) })
        view.addView(ranges(), FrameLayout.LayoutParams(ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT, Gravity.END or Gravity.CENTER_VERTICAL).apply { marginEnd = dp(12) })
        view.addView(controls(), FrameLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT, Gravity.BOTTOM).apply { setMargins(dp(10), 0, dp(10), dp(10)) })
    }

    private fun floating(v: View, radius: Int) {
        v.background = PlentyUi.rounded(context, card, radius)
        v.elevation = dp(4).toFloat()
    }

    private fun header(): View {
        val box = LinearLayout(context).apply { orientation = LinearLayout.HORIZONTAL; gravity = Gravity.CENTER_VERTICAL; setPadding(dp(14), dp(10), dp(14), dp(10)) }
        floating(box, 22)
        box.addView(View(context).apply { background = GradientDrawable().apply { shape = GradientDrawable.OVAL; setColor(0xFFE0412E.toInt()) } }, LinearLayout.LayoutParams(dp(9), dp(9)).apply { marginEnd = dp(8) })
        val words = LinearLayout(context).apply { orientation = LinearLayout.VERTICAL }
        words.addView(PlentyUi.text(context, "Live radar from BOM", 1f, text, bold = true))
        words.addView(PlentyUi.text(context, "The last hour, every 10 minutes", 0.8f, PlentyTheme.mix(text, card, 0.4f)))
        box.addView(words)
        return box
    }

    private fun ranges(): View {
        val col = LinearLayout(context).apply { orientation = LinearLayout.VERTICAL }
        listOf("64 km" to 10.0, "128 km" to 9.0, "256 km" to 8.0, "512 km" to 7.0).forEach { (label, zoom) ->
            col.addView(PlentyUi.text(context, label.substringBefore(" "), 0.8f, text, bold = true).apply {
                gravity = Gravity.CENTER
                minimumHeight = dp(44)
                floating(this, 14)
                contentDescription = "Show $label around the place"
                setOnClickListener { map.controller.animateTo(place?.let { GeoPoint(it.lat, it.lon) } ?: map.mapCenter, zoom, 400L) }
            }, LinearLayout.LayoutParams(dp(54), ViewGroup.LayoutParams.WRAP_CONTENT).apply { bottomMargin = dp(6) })
        }
        return col
    }

    private fun controls(): View {
        val box = LinearLayout(context).apply { orientation = LinearLayout.VERTICAL; setPadding(dp(14), dp(12), dp(14), dp(12)) }
        floating(box, 24)
        val row = LinearLayout(context).apply { orientation = LinearLayout.HORIZONTAL; gravity = Gravity.CENTER_VERTICAL }
        play = ImageView(context).apply {
            setImageResource(R.drawable.w_ic_pause)
            imageTintList = android.content.res.ColorStateList.valueOf(PlentyTheme.onColor(PlentyTheme.buttonColor(context)))
            background = PlentyUi.rounded(context, PlentyTheme.buttonColor(context), 22)
            setPadding(dp(11), dp(11), dp(11), dp(11))
            contentDescription = "Pause the radar loop"
            setOnClickListener { setPlaying(!playing) }
        }
        row.addView(play, LinearLayout.LayoutParams(dp(44), dp(44)))
        val right = LinearLayout(context).apply { orientation = LinearLayout.VERTICAL; setPadding(dp(10), 0, 0, 0) }
        timeLabel = PlentyUi.text(context, "", 0.85f, text, bold = true)
        right.addView(timeLabel)
        seek = SeekBar(context).apply {
            setOnSeekBarChangeListener(object : SeekBar.OnSeekBarChangeListener {
                override fun onProgressChanged(s: SeekBar?, progress: Int, fromUser: Boolean) {
                    if (fromUser) { setPlaying(false); showFrame(progress) }
                }
                override fun onStartTrackingTouch(s: SeekBar?) {}
                override fun onStopTrackingTouch(s: SeekBar?) {}
            })
            contentDescription = "Radar time"
        }
        right.addView(seek)
        row.addView(right, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
        box.addView(row)
        val key = LinearLayout(context).apply { orientation = LinearLayout.HORIZONTAL; gravity = Gravity.CENTER_VERTICAL; setPadding(0, dp(8), 0, 0) }
        key.addView(PlentyUi.text(context, "Light", 0.75f, PlentyTheme.mix(text, card, 0.4f)))
        key.addView(View(context).apply {
            background = GradientDrawable(GradientDrawable.Orientation.LEFT_RIGHT, intArrayOf(0xFFB4E5F0.toInt(), 0xFF7FD27A.toInt(), 0xFFF2D33C.toInt(), 0xFFE8913A.toInt(), 0xFFE0412E.toInt(), 0xFF8E1F6E.toInt())).apply { cornerRadius = dp(4).toFloat() }
            importantForAccessibility = View.IMPORTANT_FOR_ACCESSIBILITY_NO
        }, LinearLayout.LayoutParams(0, dp(8), 1f).apply { marginStart = dp(6); marginEnd = dp(6) })
        key.addView(PlentyUi.text(context, "Hail", 0.75f, PlentyTheme.mix(text, card, 0.4f)))
        box.addView(key)
        box.addView(PlentyUi.text(context, "Radar © Bureau of Meteorology · Map © OpenStreetMap contributors", 0.7f, PlentyTheme.mix(text, card, 0.45f)).apply { setPadding(0, dp(6), 0, 0) })
        return box
    }

    /** Shows the radar for a place: centres the map and loads the last hour's frames. */
    fun show(p: Place, zone: TimeZone) {
        this.zone = zone
        val moved = place?.id != p.id
        place = p
        if (moved) {
            map.controller.setZoom(8.0)
            map.controller.setCenter(GeoPoint(p.lat, p.lon))
            marker?.let { map.overlays.remove(it) }
            marker = Marker(map).apply {
                position = GeoPoint(p.lat, p.lon)
                setAnchor(Marker.ANCHOR_CENTER, Marker.ANCHOR_CENTER)
                icon = GradientDrawable().apply { shape = GradientDrawable.OVAL; setColor(Color.WHITE); setStroke(dp(4), 0xFF13233A.toInt()); setSize(dp(18), dp(18)) }
                title = p.name
                infoWindow = null
            }
            map.overlays.add(marker)
        }
        loadFrames()
    }

    private fun loadFrames() {
        overlays.forEach { map.overlays.remove(it); it.onDetach(map) }
        overlays.clear()
        frames = RadarTimes.timestamps()
        frames.forEach { (stamp, _) ->
            val source = object : OnlineTileSourceBase(stamp, 3, 10, 256, ".png", arrayOf("${Bom.RADAR_TILES}/$stamp"), "© Bureau of Meteorology", TileSourcePolicy(2, 0)) {
                override fun getTileURLString(index: Long) = "$baseUrl/${MapTileIndex.getZoom(index)}/${MapTileIndex.getX(index)}/${MapTileIndex.getY(index)}$mImageFilenameEnding"
            }
            val o = TilesOverlay(MapTileProviderBasic(context, source), context).apply {
                loadingBackgroundColor = Color.TRANSPARENT
                loadingLineColor = Color.TRANSPARENT
                isEnabled = false
            }
            overlays.add(o)
            // under the place's dot
            map.overlays.add(0, o)
        }
        seek.max = (frames.size - 1).coerceAtLeast(0)
        showFrame(frames.size - 1)
    }

    private fun showFrame(i: Int) {
        if (frames.isEmpty()) return
        frame = i.coerceIn(0, frames.size - 1)
        overlays.forEachIndexed { k, o -> o.isEnabled = k == frame }
        seek.progress = frame
        val label = Words.time(context, frames[frame].second, zone)
        timeLabel.text = if (frame == frames.size - 1) "$label · latest" else label
        map.invalidate()
    }

    private val tick = object : Runnable {
        override fun run() {
            if (!playing || frames.isEmpty()) return
            // hold on the latest frame a little longer
            val next = if (frame >= frames.size - 1) 0 else frame + 1
            showFrame(next)
            handler.postDelayed(this, if (next == frames.size - 1) 1800 else if (PlentyTheme.reduceMotion(context)) 1400 else 700)
        }
    }

    private fun setPlaying(on: Boolean) {
        playing = on
        play.setImageResource(if (on) R.drawable.w_ic_pause else R.drawable.w_ic_play)
        play.contentDescription = if (on) "Pause the radar loop" else "Play the radar loop"
        handler.removeCallbacks(tick)
        if (on) handler.postDelayed(tick, 700)
    }

    fun resume() {
        map.onResume()
        if (PlentyTheme.reduceMotion(context)) setPlaying(false) else setPlaying(playing)
    }

    fun pause() {
        handler.removeCallbacks(tick)
        map.onPause()
    }

    fun destroy() {
        handler.removeCallbacks(tick)
        map.onDetach()
    }
}

/** The radar's frame times. */
object RadarTimes {
        private val stamp = DateTimeFormatter.ofPattern("yyyyMMddHHmm")

        /**
         * The last hour's radar frames, oldest first, every 10 minutes (BOM's tiles appear a few minutes after each
         * 10-minute mark, so the newest is the mark before last).
         */
        fun timestamps(now: ZonedDateTime = ZonedDateTime.now(ZoneOffset.UTC), count: Int = 7): List<Pair<String, Long>> {
            val atTen = now.withSecond(0).withNano(0).withMinute((now.minute / 10) * 10)
            return (count downTo 1).map { i ->
                val t = atTen.minusMinutes(i * 10L)
                t.format(stamp) to t.toInstant().toEpochMilli()
            }
        }
    
}
