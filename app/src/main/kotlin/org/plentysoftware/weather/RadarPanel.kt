package org.plentysoftware.weather

import android.annotation.SuppressLint
import android.app.Activity
import android.content.Context
import android.graphics.Bitmap
import android.graphics.BitmapFactory
import android.graphics.Canvas
import android.graphics.Color
import android.graphics.Matrix
import android.graphics.Paint
import android.graphics.drawable.GradientDrawable
import android.os.Handler
import android.os.Looper
import android.view.GestureDetector
import android.view.Gravity
import android.view.MotionEvent
import android.view.ScaleGestureDetector
import android.view.View
import android.view.ViewGroup
import android.widget.FrameLayout
import android.widget.ImageView
import android.widget.LinearLayout
import android.widget.ProgressBar
import android.widget.SeekBar
import android.widget.TextView
import org.fossify.commons.extensions.getProperBackgroundColor
import org.fossify.commons.extensions.getProperTextColor
import org.plentysoftware.theme.PlentyTheme
import org.plentysoftware.ui.PlentyChoice
import org.plentysoftware.ui.PlentyDialogs
import org.plentysoftware.ui.PlentyUi
import org.plentysoftware.ui.choose
import java.util.TimeZone
import kotlin.math.roundToInt

/**
 * The rain radar (0.2.0): BOM's own radar pictures for the place's nearest radar, the last hour of them, on BOM's own
 * background, topography, towns and range rings ([RadarFeed]). Our controls sit on top: which radar, the range
 * (64 to 512 km, whichever that radar has), play, the timeline and the colour key. Pinch to zoom, drag to look
 * around, double-tap to go back.
 */
@SuppressLint("ClickableViewAccessibility", "ViewConstructor")
class RadarPanel(private val activity: Activity) {
    private val context: Context get() = activity
    val view: FrameLayout = FrameLayout(activity)
    private val picture = RadarPicture(activity)
    private var loaded: RadarFeed.Loaded? = null
    private var frameBitmaps: List<Bitmap?> = emptyList()
    private var frame = 0
    private var playing = true
    private val handler = Handler(Looper.getMainLooper())
    private lateinit var title: TextView
    private lateinit var subtitle: TextView
    private lateinit var timeLabel: TextView
    private lateinit var seek: SeekBar
    private lateinit var play: ImageView
    private lateinit var rangeBox: LinearLayout
    private lateinit var status: LinearLayout
    private lateinit var statusText: TextView
    private lateinit var statusBar: ProgressBar
    private lateinit var retry: TextView
    private var zone: TimeZone = TimeZone.getDefault()
    private var place: Place? = null
    private var radar: RadarFeed.Radar? = null
    private var km = RadarPrefs.km(activity)
    private var loadId = 0
    private var loadedAt = 0L
    private val card = PlentyUi.cardColor(activity)
    private val text = activity.getProperTextColor()
    private val muted = PlentyTheme.mix(text, card, 0.4f)
    private fun dp(v: Int) = PlentyUi.dp(activity, v)

    init {
        view.setBackgroundColor(activity.getProperBackgroundColor())
        view.addView(picture, FrameLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT))
        view.addView(header(), FrameLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT, Gravity.TOP).apply { setMargins(dp(12), dp(12), dp(12), 0) })
        rangeBox = LinearLayout(activity).apply { orientation = LinearLayout.VERTICAL }
        view.addView(rangeBox, FrameLayout.LayoutParams(ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT, Gravity.END or Gravity.CENTER_VERTICAL).apply { marginEnd = dp(12) })
        view.addView(statusCard(), FrameLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT, Gravity.CENTER).apply { setMargins(dp(40), 0, dp(40), 0) })
        view.addView(controls(), FrameLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT, Gravity.BOTTOM).apply { setMargins(dp(10), 0, dp(10), dp(10)) })
        picture.contentDescription = "Rain radar picture from the Bureau of Meteorology"
    }

    private fun floating(v: View, radius: Int) {
        v.background = PlentyUi.rounded(context, card, radius)
        v.elevation = dp(4).toFloat()
    }

    private fun header(): View {
        val box = LinearLayout(context).apply { orientation = LinearLayout.HORIZONTAL; gravity = Gravity.CENTER_VERTICAL; setPadding(dp(14), dp(10), dp(8), dp(10)) }
        floating(box, 22)
        box.addView(View(context).apply { background = GradientDrawable().apply { shape = GradientDrawable.OVAL; setColor(0xFFE0412E.toInt()) } }, LinearLayout.LayoutParams(dp(9), dp(9)).apply { marginEnd = dp(8) })
        val words = LinearLayout(context).apply { orientation = LinearLayout.VERTICAL }
        title = PlentyUi.text(context, context.getString(R.string.w_radar_title), 1f, text, bold = true)
        subtitle = PlentyUi.text(context, "", 0.8f, muted)
        words.addView(title)
        words.addView(subtitle)
        box.addView(words, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
        box.addView(PlentyUi.text(context, context.getString(R.string.w_radar_change), 0.88f, PlentyTheme.textAccent(context), bold = true).apply {
            minHeight = dp(44); gravity = Gravity.CENTER; setPadding(dp(10), 0, dp(8), 0)
            contentDescription = context.getString(R.string.w_radar_change_desc)
            setOnClickListener { pickRadar() }
        })
        return box
    }

    private fun statusCard(): View {
        status = LinearLayout(context).apply { orientation = LinearLayout.VERTICAL; gravity = Gravity.CENTER_HORIZONTAL; setPadding(dp(18), dp(16), dp(18), dp(16)) }
        floating(status, 20)
        statusText = PlentyUi.text(context, "", 0.95f, text, bold = true).apply { gravity = Gravity.CENTER }
        statusBar = ProgressBar(context, null, android.R.attr.progressBarStyleHorizontal).apply {
            progressTintList = android.content.res.ColorStateList.valueOf(PlentyTheme.buttonColor(context))
        }
        retry = PlentyUi.text(context, context.getString(R.string.w_try_again), 0.95f, PlentyTheme.onColor(PlentyTheme.buttonColor(context)), bold = true).apply {
            gravity = Gravity.CENTER; minHeight = dp(44)
            background = PlentyUi.rounded(context, PlentyTheme.buttonColor(context), 16)
            setOnClickListener { reload() }
        }
        status.addView(statusText)
        status.addView(statusBar, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT).apply { topMargin = dp(10) })
        status.addView(retry, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT).apply { topMargin = dp(10) })
        status.addView(PlentyUi.text(context, context.getString(R.string.w_connection_check), 0.88f, PlentyTheme.textAccent(context), bold = true).apply {
            gravity = Gravity.CENTER; minHeight = dp(44); tag = "check"
            setOnClickListener { ConnectionCheck.show(activity, place) }
        })
        return status
    }

    private fun showStatus(words: String?, progress: Pair<Int, Int>? = null, failed: Boolean = false) {
        if (words == null) {
            status.visibility = View.GONE
            return
        }
        status.visibility = View.VISIBLE
        statusText.text = words
        statusBar.visibility = if (failed) View.GONE else View.VISIBLE
        statusBar.isIndeterminate = progress == null || progress.first == 0
        progress?.let { statusBar.max = it.second.coerceAtLeast(1); statusBar.progress = it.first }
        retry.visibility = if (failed) View.VISIBLE else View.GONE
        status.findViewWithTag<View>("check")?.visibility = if (failed) View.VISIBLE else View.GONE
        status.announceForAccessibility(words)
    }

    private fun drawRanges() {
        rangeBox.removeAllViews()
        val r = radar ?: return
        r.views.map { it.km }.forEach { k ->
            val on = k == km
            val bg = if (on) PlentyTheme.buttonColor(context) else card
            rangeBox.addView(PlentyUi.text(context, "$k", 0.8f, if (on) PlentyTheme.onColor(bg) else text, bold = true).apply {
                gravity = Gravity.CENTER
                minimumHeight = dp(44)
                background = PlentyUi.rounded(context, bg, 14)
                elevation = dp(4).toFloat()
                contentDescription = "Show $k kilometres around the radar" + if (on) ", showing" else ""
                setOnClickListener { if (k != km) { km = k; RadarPrefs.setKm(context, k); drawRanges(); reload() } }
            }, LinearLayout.LayoutParams(dp(54), ViewGroup.LayoutParams.WRAP_CONTENT).apply { bottomMargin = dp(6) })
        }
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
        key.addView(PlentyUi.text(context, "Light", 0.75f, muted))
        // BOM's own colour scale for its radar pictures, light to extreme
        key.addView(View(context).apply {
            background = GradientDrawable(
                GradientDrawable.Orientation.LEFT_RIGHT,
                intArrayOf(0xFFF5F5FF.toInt(), 0xFFB4B4FF.toInt(), 0xFF7878FF.toInt(), 0xFF1414FF.toInt(), 0xFF00D8C3.toInt(), 0xFF009690.toInt(), 0xFF006666.toInt(), 0xFFFFFF00.toInt(), 0xFFFFC800.toInt(), 0xFFFF9600.toInt(), 0xFFFF6400.toInt(), 0xFFFF0000.toInt(), 0xFFC80000.toInt(), 0xFF780000.toInt(), 0xFF280000.toInt()),
            ).apply { cornerRadius = dp(4).toFloat() }
            importantForAccessibility = View.IMPORTANT_FOR_ACCESSIBILITY_NO
        }, LinearLayout.LayoutParams(0, dp(8), 1f).apply { marginStart = dp(6); marginEnd = dp(6) })
        key.addView(PlentyUi.text(context, "Heavy, hail", 0.75f, muted))
        box.addView(key)
        box.addView(PlentyUi.text(context, context.getString(R.string.w_radar_credit), 0.7f, PlentyTheme.mix(text, card, 0.45f)).apply { setPadding(0, dp(6), 0, 0) })
        return box
    }

    /** Shows the radar for a place: its radar (nearest, or the one picked), at the range last used. */
    fun show(p: Place, zone: TimeZone) {
        this.zone = zone
        val moved = place?.id != p.id
        place = p
        val r = RadarFeed.forPlace(context, p)
        if (r == null) {
            radar = null
            subtitle.text = ""
            drawRanges()
            picture.set(null, null, null, null)
            showStatus(context.getString(R.string.w_radar_none_near), failed = true)
            retry.visibility = View.GONE
            return
        }
        val changed = moved || radar?.id != r.id
        radar = r
        if (r.view(km) == null) km = r.views.map { it.km }.minByOrNull { kotlin.math.abs(it - km) } ?: 128
        drawRanges()
        // the pictures are a few minutes old at most: going back to the tab doesn't fetch again unless they're stale
        if (changed || loaded == null || System.currentTimeMillis() - loadedAt > 5 * 60_000) reload()
    }

    private fun reload() {
        val r = radar ?: return
        val v = r.view(km) ?: return
        val p = place ?: return
        val id = ++loadId
        setPlaying(false)
        subtitle.text = "${r.name} · ${v.km} km"
        if (loaded == null || loaded?.radar?.id != r.id || loaded?.res != v.res) {
            picture.set(null, null, null, null)
            timeLabel.text = ""
        }
        showStatus(context.getString(R.string.w_radar_loading))
        Thread {
            val result = runCatching {
                RadarFeed.load(context, r, v.res) { done, total -> activity.runOnUiThread { if (id == loadId) showStatus(context.getString(R.string.w_radar_loading_n, done, total), done to total) } }
            }
            val got = result.getOrNull()
            val bitmaps = got?.frames?.map { (_, f) -> runCatching { BitmapFactory.decodeFile(f.path) }.getOrNull() }.orEmpty()
            val under = got?.base(true)
            val over = got?.base(false)
            activity.runOnUiThread {
                if (id != loadId || activity.isFinishing || activity.isDestroyed) return@runOnUiThread
                if (got == null) {
                    showStatus(context.getString(R.string.w_radar_failed, Net.why(result.exceptionOrNull())), failed = true)
                    return@runOnUiThread
                }
                if (got.frames.isEmpty()) {
                    showStatus(context.getString(R.string.w_radar_no_pictures, r.name), failed = true)
                    return@runOnUiThread
                }
                loaded = got
                loadedAt = System.currentTimeMillis()
                frameBitmaps = bitmaps
                picture.set(under, over, RadarFeed.position(r, v, p.lat, p.lon), null)
                seek.max = (got.frames.size - 1).coerceAtLeast(0)
                showStatus(null)
                showFrame(got.frames.size - 1)
                setPlaying(!PlentyTheme.reduceMotion(context))
            }
        }.apply { isDaemon = true; name = "radar" }.start()
    }

    private fun showFrame(i: Int) {
        val l = loaded ?: return
        if (l.frames.isEmpty()) return
        frame = i.coerceIn(0, l.frames.size - 1)
        picture.frame = frameBitmaps.getOrNull(frame)
        seek.progress = frame
        val at = l.frames[frame].first.at
        val label = Words.time(context, at, zone)
        val ago = ((System.currentTimeMillis() - at) / 60_000).toInt()
        timeLabel.text = if (frame == l.frames.size - 1) "$label · latest ($ago min ago)" else label
        picture.contentDescription = "Rain radar from ${l.radar.name}, $label"
    }

    private val tick = object : Runnable {
        override fun run() {
            val l = loaded ?: return
            if (!playing || l.frames.isEmpty()) return
            // hold on the latest picture a little longer
            val next = if (frame >= l.frames.size - 1) 0 else frame + 1
            showFrame(next)
            handler.postDelayed(this, if (next == l.frames.size - 1) 1800 else if (PlentyTheme.reduceMotion(context)) 1400 else 650)
        }
    }

    private fun setPlaying(on: Boolean) {
        playing = on
        play.setImageResource(if (on) R.drawable.w_ic_pause else R.drawable.w_ic_play)
        play.contentDescription = if (on) "Pause the radar loop" else "Play the radar loop"
        handler.removeCallbacks(tick)
        if (on && loaded != null) handler.postDelayed(tick, 650)
    }

    private fun pickRadar() {
        val p = place ?: return
        val near = RadarFeed.nearest(context, p.lat, p.lon, 8)
        val picked = RadarPrefs.radarFor(context, p.id)
        val choices = near.map { (r, d) ->
            PlentyChoice(r.name + if (r.id == radar?.id) " (showing)" else "", "${d.roundToInt()} km away · ${r.views.joinToString(", ") { "${it.km}" }} km views") {
                RadarPrefs.setRadar(context, p.id, if (near.firstOrNull()?.first?.id == r.id) null else r.id)
                show(p, zone)
            }
        }.toMutableList()
        if (picked != null) choices.add(0, PlentyChoice(context.getString(R.string.w_radar_nearest), null) { RadarPrefs.setRadar(context, p.id, null); show(p, zone) })
        PlentyDialogs.choose(activity, context.getString(R.string.w_radar_pick_title), context.getString(R.string.w_radar_pick_text, p.name), choices)
    }

    fun resume() {
        if (loaded != null && System.currentTimeMillis() - loadedAt > 5 * 60_000) reload()
        else setPlaying(playing && !PlentyTheme.reduceMotion(context))
    }

    fun pause() {
        handler.removeCallbacks(tick)
    }

    fun destroy() {
        handler.removeCallbacks(tick)
        loadId++
    }
}

/**
 * The radar picture: BOM's layers under the rain, the rain, BOM's layers over it, and a dot for the place. Fits the
 * screen; pinch to zoom (up to 5x), drag to look around, double-tap to fit again.
 */
@SuppressLint("ViewConstructor")
class RadarPicture(context: Context) : View(context) {
    private var under: Bitmap? = null
    private var over: Bitmap? = null
    private var dot: Pair<Double, Double>? = null
    var frame: Bitmap? = null
        set(v) { field = v; invalidate() }
    private val paint = Paint(Paint.FILTER_BITMAP_FLAG or Paint.ANTI_ALIAS_FLAG)
    private val dotPaint = Paint(Paint.ANTI_ALIAS_FLAG)
    private var scale = 1f
    private var dx = 0f
    private var dy = 0f
    private val dp = context.resources.displayMetrics.density

    fun set(under: Bitmap?, over: Bitmap?, dot: Pair<Double, Double>?, frame: Bitmap?) {
        this.under = under
        this.over = over
        this.dot = dot
        this.frame = frame
        scale = 1f; dx = 0f; dy = 0f
        invalidate()
    }

    private val scaler = ScaleGestureDetector(context, object : ScaleGestureDetector.SimpleOnScaleGestureListener() {
        override fun onScale(d: ScaleGestureDetector): Boolean {
            val old = scale
            scale = (scale * d.scaleFactor).coerceIn(1f, 5f)
            val f = scale / old
            dx = d.focusX - (d.focusX - dx) * f
            dy = d.focusY - (d.focusY - dy) * f
            clamp(); invalidate()
            return true
        }
    })

    private val gestures = GestureDetector(context, object : GestureDetector.SimpleOnGestureListener() {
        override fun onScroll(e1: MotionEvent?, e2: MotionEvent, distanceX: Float, distanceY: Float): Boolean {
            if (scale <= 1f) return false
            dx -= distanceX; dy -= distanceY
            clamp(); invalidate()
            return true
        }

        override fun onDoubleTap(e: MotionEvent): Boolean {
            if (scale > 1f) { scale = 1f; dx = 0f; dy = 0f } else {
                scale = 2.5f; dx = e.x - e.x * 2.5f; dy = e.y - e.y * 2.5f; clamp()
            }
            invalidate()
            return true
        }
    })

    @SuppressLint("ClickableViewAccessibility")
    override fun onTouchEvent(event: MotionEvent): Boolean {
        scaler.onTouchEvent(event)
        gestures.onTouchEvent(event)
        // while zoomed in, the picture keeps the drag (it doesn't switch places)
        parent?.requestDisallowInterceptTouchEvent(scale > 1f)
        return true
    }

    private fun clamp() {
        dx = dx.coerceIn(width - width * scale, 0f)
        dy = dy.coerceIn(height - height * scale, 0f)
    }

    override fun onDraw(canvas: Canvas) {
        val base = under ?: frame ?: return
        // the square picture, as big as fits, in the middle
        val side = minOf(width, height).toFloat()
        val left = (width - side) / 2
        val top = (height - side) / 2
        val m = Matrix().apply {
            setScale(side / base.width, side / base.height)
            postTranslate(left, top)
            postScale(scale, scale)
            postTranslate(dx, dy)
        }
        under?.let { canvas.drawBitmap(it, scaled(m, it, base), paint) }
        frame?.let { canvas.drawBitmap(it, scaled(m, it, base), paint) }
        over?.let { canvas.drawBitmap(it, scaled(m, it, base), paint) }
        dot?.let { (fx, fy) ->
            val pts = floatArrayOf((fx * base.width).toFloat(), (fy * base.height).toFloat())
            m.mapPoints(pts)
            dotPaint.style = Paint.Style.FILL; dotPaint.color = Color.WHITE
            canvas.drawCircle(pts[0], pts[1], 7 * dp, dotPaint)
            dotPaint.style = Paint.Style.STROKE; dotPaint.strokeWidth = 3.5f * dp; dotPaint.color = 0xFF13233A.toInt()
            canvas.drawCircle(pts[0], pts[1], 7 * dp, dotPaint)
        }
    }

    /** A layer that isn't the base's size is stretched to it (BOM's are all the same size, but just in case). */
    private fun scaled(m: Matrix, b: Bitmap, base: Bitmap): Matrix =
        if (b.width == base.width && b.height == base.height) m else Matrix(m).apply { preScale(base.width.toFloat() / b.width, base.height.toFloat() / b.height) }
}
