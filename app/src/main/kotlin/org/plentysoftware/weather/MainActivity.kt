package org.plentysoftware.weather

import android.Manifest
import android.annotation.SuppressLint
import android.content.Intent
import android.graphics.Color
import android.graphics.Typeface
import android.os.Bundle
import android.text.TextUtils
import android.view.GestureDetector
import android.view.Gravity
import android.view.MotionEvent
import android.view.View
import android.view.ViewGroup
import android.widget.FrameLayout
import android.widget.HorizontalScrollView
import android.widget.ImageView
import android.widget.LinearLayout
import android.widget.ScrollView
import android.widget.TextView
import androidx.core.view.ViewCompat
import androidx.swiperefreshlayout.widget.SwipeRefreshLayout
import org.fossify.commons.activities.BaseSimpleActivity
import org.fossify.commons.extensions.getProperBackgroundColor
import org.fossify.commons.extensions.getProperTextColor
import org.fossify.commons.extensions.setNavigationBarAppearance
import org.fossify.commons.extensions.setStatusBarAppearance
import org.fossify.commons.extensions.toast
import org.plentysoftware.theme.PlentyTheme
import org.plentysoftware.ui.PlentyBottomBar
import org.plentysoftware.ui.PlentyTopBar
import org.plentysoftware.ui.PlentyUi
import java.util.TimeZone
import java.util.concurrent.Executors
import kotlin.math.abs
import kotlin.math.roundToInt

abstract class WeatherBaseActivity : BaseSimpleActivity() {
    override fun getAppIconIDs() = arrayListOf(R.mipmap.ic_launcher)
    override fun getAppLauncherName() = getString(R.string.app_launcher_name)
    override fun getRepositoryName() = null
}

/**
 * Plenty Weather: the place's weather in the coloured top bar, then Today (the long scroll), Hourly, Week, Radar and
 * Alerts along the bottomBar. Swipe sideways (or tap the dots) to go between places.
 */
class MainActivity : WeatherBaseActivity() {
    private val prefs by lazy { WeatherPrefs(this) }
    private val work = Executors.newSingleThreadExecutor()
    private lateinit var topBar: PlentyTopBar
    private lateinit var bottomBar: PlentyBottomBar
    private lateinit var content: FrameLayout
    private var places: List<Place> = emptyList()
    private var weather: Weather? = null
    private var tab = TODAY
    private var loading = false
    private var refresher: SwipeRefreshLayout? = null
    private var radar: RadarPanel? = null
    private var hourlyMetric = "temp"
    private var openDay = 0
    private val openWarnings = HashMap<String, String?>()

    private val place: Place? get() = places.getOrNull(prefs.selected.coerceIn(0, (places.size - 1).coerceAtLeast(0)))
    private val zone: TimeZone get() = place?.timezone?.let { TimeZone.getTimeZone(it) } ?: TimeZone.getDefault()
    private val units by lazy { Units.of(this) }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        tab = savedInstanceState?.getString("tab") ?: intent.getStringExtra(EXTRA_TAB) ?: TODAY
        // opened from a widget: show that widget's place
        if (savedInstanceState == null) intent.getStringExtra(EXTRA_PLACE)?.let { id -> Places.all(this).indexOfFirst { it.id == id }.takeIf { it >= 0 }?.let { prefs.selected = it } }
        val root = LinearLayout(this).apply { orientation = LinearLayout.VERTICAL }
        topBar = PlentyTopBar(this)
        content = FrameLayout(this)
        bottomBar = PlentyBottomBar(this)
        root.addView(topBar, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT))
        root.addView(content, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, 0, 1f))
        root.addView(bottomBar, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT))
        setContentView(root)
        androidx.core.view.WindowCompat.setDecorFitsSystemWindows(window, false)
        topBar.addAction(org.fossify.commons.R.drawable.ic_settings_cog_vector, getString(R.string.w_settings)) {
            startActivity(Intent(this, WeatherSettingsActivity::class.java))
        }
        topBar.setOnClickListener { openPlaces() }
        bottomBar.setTabs(
            listOf(
                PlentyBottomBar.Tab(TODAY, R.drawable.w_ic_today, getString(R.string.w_today)),
                PlentyBottomBar.Tab(HOURLY, R.drawable.w_ic_hourly, getString(R.string.w_hourly)),
                PlentyBottomBar.Tab(WEEK, R.drawable.w_ic_week, getString(R.string.w_week)),
                PlentyBottomBar.Tab(RADAR, R.drawable.w_ic_radar, getString(R.string.w_radar)),
                PlentyBottomBar.Tab(ALERTS, R.drawable.w_ic_alerts, getString(R.string.w_alerts)),
            ),
            tab,
        )
        bottomBar.onSelect = { id -> tab = id; draw() }
        bottomBar.onReselect = { if (it == TODAY) (content.getChildAt(0) as? ViewGroup)?.let { v -> scrollTop(v) } }
        handleIncoming(intent)
        org.plentysoftware.welcome.PlentyWelcome.maybeShow(this)
    }

    override fun onNewIntent(intent: Intent) {
        super.onNewIntent(intent)
        intent.getStringExtra(EXTRA_TAB)?.let { tab = it; bottomBar.select(it) }
        intent.getStringExtra(EXTRA_PLACE)?.let { id -> places.indexOfFirst { it.id == id }.takeIf { it >= 0 }?.let { prefs.selected = it } }
        handleIncoming(intent)
        load(force = false)
    }

    /** A place handed over by another app: a geo: link (Plenty Maps' Share), or any map app's shared link or text. */
    private fun handleIncoming(i: Intent?) {
        val incoming = when (i?.action) {
            Intent.ACTION_VIEW -> i.dataString
            Intent.ACTION_SEND -> listOfNotNull(i.getStringExtra(Intent.EXTRA_SUBJECT), i.getStringExtra(Intent.EXTRA_TEXT)).joinToString("\n").ifBlank { null }
            else -> null
        } ?: return
        i?.action = null
        PlaceAdder.fromText(this, incoming, added = { p ->
            places = Places.all(this)
            prefs.selected = places.indexOfFirst { it.id == p.id }.coerceAtLeast(0)
            weather = WeatherRepo.cached(this, p)
            toast(getString(R.string.w_added, p.name))
            draw()
            load(force = true)
        }, none = { toast(R.string.w_shared_none) })
    }

    override fun onSaveInstanceState(outState: Bundle) {
        super.onSaveInstanceState(outState)
        outState.putString("tab", tab)
    }

    override fun onResume() {
        super.onResume()
        topBar.colour()
        bottomBar.colour()
        val page = getProperBackgroundColor()
        window.setStatusBarAppearance(PlentyTheme.shownBarColor(this))
        window.setNavigationBarAppearance(page)
        content.setBackgroundColor(page)
        places = Places.all(this)
        weather = place?.let { WeatherRepo.cached(this, it) }
        draw()
        refreshMyLocation()
        load(force = false)
        AlertWorker.schedule(this)
    }

    override fun onPause() {
        super.onPause()
        radar?.pause()
    }

    override fun onDestroy() {
        super.onDestroy()
        radar?.destroy()
        work.shutdown()
    }

    // ---------------------------------------------------------------- loading

    /** Sources answered so far in the load running now (for the first-load progress). */
    private var loadDone = 0
    private var loadTotal = 0
    private var autoRetried = false

    private fun load(force: Boolean) {
        val p = place ?: return
        if (loading) return
        if (!force && WeatherRepo.isFresh(this, p) && weather != null) return
        loading = true
        loadDone = 0
        loadTotal = expectedSources(p)
        // with weather already on screen, only the small "Updating" line shows: no spinner over it
        refresher?.isRefreshing = force && weather != null
        drawTop()
        if (weather == null) draw()
        Thread {
            val result = runCatching {
                WeatherRepo.fetch(this, p) { _, partial ->
                    runOnUiThread {
                        if (isFinishing || isDestroyed) return@runOnUiThread
                        loadDone++
                        // fill in as answers arrive, but don't redraw a screen that's already showing weather
                        // on every answer (it would jump while being read): only the first time
                        if (place?.id == p.id && (weather == null || weather?.isEmpty == true) && !partial.isEmpty) {
                            weather = partial
                            draw()
                        } else if (weather == null) draw() else drawTop()
                    }
                }
            }.getOrNull()
            runOnUiThread {
                loading = false
                refresher?.isRefreshing = false
                if (isFinishing || isDestroyed) return@runOnUiThread
                if (result != null) {
                    val (updated, w) = result
                    if (updated != p) Places.update(this, updated)
                    places = Places.all(this)
                    if (place?.id == p.id && !(w.isEmpty && weather?.isEmpty == false)) weather = w
                    WeatherWidget.updateAll(this)
                }
                draw()
                if (pendingReload) {
                    pendingReload = false
                    load(force = true)
                    return@runOnUiThread
                }
                // nothing came at all on a first load: try once more by itself in 20 seconds
                if ((weather == null || weather?.isEmpty == true) && !autoRetried) {
                    autoRetried = true
                    content.postDelayed({ if (!isFinishing && !isDestroyed) load(force = true) }, 20_000)
                }
            }
        }.apply { name = "weather-load"; isDaemon = true }.start()
    }

    /** How many sources a load asks (for the progress bar). */
    private fun expectedSources(p: Place): Int {
        var n = 1 + if (prefs.srcAir == WeatherPrefs.OM) 1 else 0
        if (p.inAustralia) {
            if (prefs.srcNow == WeatherPrefs.BOM) n++
            if (prefs.srcForecast == WeatherPrefs.BOM) n += 2
            if (prefs.srcWarnings == WeatherPrefs.BOM) n++
        }
        return n
    }

    /**
     * My location follows the phone: once per open, if it moved more than 2 km (or was never named), the place moves
     * and the weather is fetched for where it is now.
     */
    private fun refreshMyLocation() {
        val mine = places.firstOrNull { it.mine } ?: return
        if (!Here.allowed(this)) return
        Here.find(this) { loc ->
            loc ?: return@find
            if (Geo.km(mine.lat, mine.lon, loc.latitude, loc.longitude) < 2 && mine.name != getString(R.string.w_my_location)) return@find
            Thread {
                val named = PlaceAdder.timed(6_000) { Here.named(this, loc.latitude, loc.longitude) }
                val moved = mine.copy(
                    lat = loc.latitude, lon = loc.longitude,
                    name = named?.first ?: getString(R.string.w_my_location), area = named?.second ?: "",
                    geohash = named?.third, timezone = null,
                )
                Places.update(this, moved)
                runOnUiThread {
                    if (isFinishing || isDestroyed) return@runOnUiThread
                    places = Places.all(this)
                    if (place?.id == mine.id) {
                        drawTop()
                        if (loading) pendingReload = true else load(force = true)
                    }
                }
            }.apply { isDaemon = true }.start()
        }
    }

    /** My location moved while weather was loading for the old spot: load again when that's done. */
    private var pendingReload = false

    private fun switchPlace(by: Int) {
        if (places.size < 2) return
        val next = (prefs.selected + by).coerceIn(0, places.size - 1)
        if (next == prefs.selected) return
        prefs.selected = next
        openDay = 0
        weather = place?.let { WeatherRepo.cached(this, it) }
        draw()
        load(force = false)
    }

    private fun openPlaces() = startActivity(Intent(this, PlacesActivity::class.java))

    // ---------------------------------------------------------------- drawing

    private val ink get() = getProperTextColor()
    private val muted get() = PlentyTheme.mix(getProperTextColor(), getProperBackgroundColor(), 0.4f)
    private val accent get() = PlentyTheme.textAccent(this)
    private val card get() = PlentyUi.cardColor(this)
    private fun dp(v: Int) = PlentyUi.dp(this, v)

    private fun draw() {
        drawTop()
        if (tab != RADAR) {
            radar?.pause()
        }
        content.removeAllViews()
        refresher = null
        val p = place
        if (p == null) {
            content.addView(scroller(emptyPlaces()))
            return
        }
        when (tab) {
            RADAR -> drawRadar(p)
            else -> {
                val col = column()
                when (tab) {
                    HOURLY -> hourly(col)
                    WEEK -> week(col)
                    ALERTS -> alerts(col)
                    else -> today(col)
                }
                content.addView(refreshable(scroller(col)))
            }
        }
    }

    private fun drawTop() {
        val p = place
        val w = weather?.takeIf { it.placeId == p?.id }
        topBar.setTitle(p?.name ?: getString(R.string.w_app_title))
        topBar.setSubtitle(
            when {
                p == null -> null
                places.size > 1 -> (if (p.mine) getString(R.string.w_my_location) + " · " else "") + "${prefs.selected + 1} of ${places.size}"
                p.mine -> getString(R.string.w_my_location)
                else -> p.area.takeIf { it.isNotBlank() }
            },
        )
        topBar.slot.removeAllViews()
        if (p == null) return
        val on = PlentyTheme.onColor(PlentyTheme.shownBarColor(this))
        val box = LinearLayout(this).apply { orientation = LinearLayout.VERTICAL }
        val now = w?.now
        val today = w?.days?.firstOrNull()
        if (tab == TODAY) {
            val row = LinearLayout(this).apply { orientation = LinearLayout.HORIZONTAL; gravity = Gravity.BOTTOM }
            val big = TextView(this).apply {
                this.text = units.tempNumber(now?.tempC) + "°"
                textSize = 76f
                setTextColor(on)
                typeface = Typeface.create("sans-serif-medium", Typeface.NORMAL)
                includeFontPadding = false
                letterSpacing = -0.03f
            }
            row.addView(big, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
            row.addView(ImageView(this).apply {
                setImageDrawable(ConditionIcon(now?.code ?: Condition.UNKNOWN, now?.isNight ?: false, onDark = PlentyTheme.luminance(PlentyTheme.shownBarColor(this@MainActivity)) < 0.45))
                importantForAccessibility = View.IMPORTANT_FOR_ACCESSIBILITY_NO
            }, LinearLayout.LayoutParams(dp(76), dp(76)))
            box.addView(row)
            // a condition not known yet (still loading) is left out, not shown as a dash
            val code = now?.code?.takeIf { it != Condition.UNKNOWN } ?: today?.code ?: Condition.UNKNOWN
            val cond = if (code == Condition.UNKNOWN) "" else Words.condition(code, now?.isNight ?: false)
            val feels = now?.feelsC?.let { "feels like ${units.temp(it)}" } ?: ""
            val condLine = listOf(cond, feels).filter { it.isNotEmpty() }.joinToString(" · ").replaceFirstChar { it.uppercase() }
            box.addView(PlentyUi.text(this, condLine, 1.05f, on, bold = true).apply { setPadding(0, dp(4), 0, 0) })
            val hl = listOfNotNull(today?.maxC?.let { "High ${units.temp(it)}" }, today?.minC?.let { "Low ${units.temp(it)}" }, updatedWords(w))
            box.addView(PlentyUi.text(this, hl.joinToString(" · "), 0.9f, on).apply { alpha = 0.85f; setPadding(0, dp(2), 0, 0) })
            box.contentDescription = "${units.temp(now?.tempC)}, $condLine. ${hl.joinToString(", ")}"
            box.isFocusable = true
        } else {
            val line = listOfNotNull(units.temp(now?.tempC), Words.condition(now?.code ?: Condition.UNKNOWN, now?.isNight ?: false), updatedWords(w))
            box.addView(PlentyUi.text(this, line.joinToString(" · "), 1f, on, bold = true))
        }
        if (places.size > 1) box.addView(dots(on))
        topBar.slot.addView(box)
        topBar.slot.setPadding(0, dp(2), dp(10), 0)
    }

    /** "Updated 5 min ago", or "Updating…" while new weather is on its way. */
    private fun updatedWords(w: Weather?): String? = when {
        loading && w != null && !w.isEmpty -> getString(R.string.w_updating)
        w == null || w.fetchedAt <= 0 -> null
        else -> Words.ago(w.now?.observedAt?.takeIf { o -> o > 0 } ?: w.fetchedAt)
    }

    private fun dots(on: Int) = LinearLayout(this).apply {
        orientation = LinearLayout.HORIZONTAL
        gravity = Gravity.CENTER
        setPadding(0, dp(2), 0, 0)
        places.forEachIndexed { i, p ->
            val sel = i == prefs.selected
            // the dot is small, but what's tapped is at least 24 by 24 (WCAG 2.2 target size)
            addView(FrameLayout(this@MainActivity).apply {
                addView(View(this@MainActivity).apply {
                    background = PlentyUi.rounded(this@MainActivity, if (sel) on else PlentyTheme.mix(on, PlentyTheme.shownBarColor(this@MainActivity), 0.55f), 3)
                    importantForAccessibility = View.IMPORTANT_FOR_ACCESSIBILITY_NO
                }, FrameLayout.LayoutParams(dp(if (sel) 18 else 7), dp(7), Gravity.CENTER))
                contentDescription = p.name
                isSelected = sel
                ViewCompat.setStateDescription(this, if (sel) getString(R.string.w_showing) else null)
                setOnClickListener { prefs.selected = i; openDay = 0; weather = WeatherRepo.cached(this@MainActivity, p); draw(); load(false) }
            }, LinearLayout.LayoutParams(dp(if (sel) 28 else 24), dp(24)))
        }
    }

    private fun column() = LinearLayout(this).apply {
        orientation = LinearLayout.VERTICAL
        setPadding(dp(14), dp(14), dp(14), dp(20))
    }

    private val gestures by lazy {
        GestureDetector(this, object : GestureDetector.SimpleOnGestureListener() {
            override fun onFling(e1: MotionEvent?, e2: MotionEvent, vx: Float, vy: Float): Boolean {
                if (e1 == null) return false
                val dx = e2.x - e1.x
                val dy = e2.y - e1.y
                if (abs(dx) > dp(90) && abs(dx) > abs(dy) * 1.6 && abs(vx) > 600 && !PlentyTheme.noSwiping(this@MainActivity)) {
                    switchPlace(if (dx < 0) 1 else -1)
                    return true
                }
                return false
            }
        })
    }

    @SuppressLint("ClickableViewAccessibility")
    private fun scroller(child: View) = ScrollView(this).apply {
        isFillViewport = true
        addView(child)
        setOnTouchListener { _, e -> gestures.onTouchEvent(e); false }
    }

    private fun refreshable(v: View) = SwipeRefreshLayout(this).apply {
        addView(v)
        setColorSchemeColors(PlentyTheme.buttonColor(this@MainActivity))
        setOnRefreshListener { load(force = true) }
        isRefreshing = loading
        refresher = this
    }

    private fun scrollTop(v: ViewGroup) {
        ((v as? SwipeRefreshLayout)?.getChildAt(0) as? ScrollView ?: v as? ScrollView)?.smoothScrollTo(0, 0)
    }

    private fun box(radius: Int = 20) = LinearLayout(this).apply {
        orientation = LinearLayout.VERTICAL
        background = PlentyUi.rounded(this@MainActivity, card, radius, stroke = if (PlentyTheme.highContrast(this@MainActivity) || PlentyTheme.isSimple(this@MainActivity)) muted else 0)
        setPadding(dp(14), dp(12), dp(14), dp(12))
    }

    private fun gap(col: LinearLayout, v: View, top: Int = 12) =
        col.addView(v, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT).apply { topMargin = if (col.childCount == 0) 0 else dp(top) })

    private fun heading(title: String, action: String? = null, onAction: (() -> Unit)? = null) = LinearLayout(this).apply {
        orientation = LinearLayout.HORIZONTAL
        gravity = Gravity.CENTER_VERTICAL
        addView(PlentyUi.text(this@MainActivity, title, 0.95f, ink, bold = true), LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
        if (action != null) addView(PlentyUi.text(this@MainActivity, action, 0.9f, accent, bold = true).apply {
            minHeight = dp(48); gravity = Gravity.CENTER_VERTICAL; setPadding(dp(8), 0, 0, 0)
            if (onAction != null) setOnClickListener { onAction() } else importantForAccessibility = View.IMPORTANT_FOR_ACCESSIBILITY_NO
        })
    }

    private fun emptyPlaces(): View {
        val col = column()
        val b = box()
        b.addView(PlentyUi.text(this, getString(R.string.w_empty_title), 1.2f, ink, bold = true))
        b.addView(PlentyUi.text(this, getString(R.string.w_empty_text), 0.95f, muted).apply { setPadding(0, dp(6), 0, dp(10)) })
        b.addView(button(getString(R.string.w_use_my_location)) { startActivity(Intent(this, PlacesActivity::class.java).putExtra(PlacesActivity.EXTRA_MINE, true)) })
        b.addView(button(getString(R.string.w_search_place), main = false) { openPlaces() }, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT).apply { topMargin = dp(8) })
        gap(col, b)
        return col
    }

    private fun button(label: String, main: Boolean = true, onClick: () -> Unit) = TextView(this).apply {
        this.text = label
        gravity = Gravity.CENTER
        textSize = 16f
        typeface = Typeface.DEFAULT_BOLD
        minHeight = dp(48)
        val bg = if (main) PlentyTheme.buttonColor(this@MainActivity) else PlentyTheme.mix(card, ink, 0.08f)
        setTextColor(if (main) PlentyTheme.onColor(bg) else this@MainActivity.ink)
        background = PlentyUi.rounded(this@MainActivity, bg, 16)
        setOnClickListener { onClick() }
    }

    // ---------------------------------------------------------------- Today

    private fun today(col: LinearLayout) {
        val w = weather?.takeIf { !it.isEmpty } ?: return loadingNote(col)
        w.warnings.take(3).forEach { gap(col, warningBanner(it)) }
        w.days.firstOrNull()?.let { d ->
            val words = d.text ?: d.short
            if (!words.isNullOrBlank()) {
                val b = box()
                b.addView(PlentyUi.text(this, "Today: $words", 0.95f, ink).apply { setLineSpacing(0f, 1.15f) })
                if (d.fireDanger != null && Tiles.FIRE !in prefs.tiles) b.addView(PlentyUi.text(this, "Fire danger: ${d.fireDanger}", 0.85f, muted).apply { setPadding(0, dp(6), 0, 0) })
                gap(col, b)
            }
        }
        nextHour(w)?.let { gap(col, it) }
        gap(col, next24(w))
        gap(col, next7(w))
        gap(col, tiles(w))
        problemsNote(w)?.let { gap(col, it) }
        gap(col, PlentyUi.text(this, w.credits.joinToString("\n"), 0.8f, muted).apply { gravity = Gravity.CENTER; setLineSpacing(0f, 1.2f) }, 16)
    }

    private fun loadingNote(col: LinearLayout) {
        val b = box()
        if (loading) {
            b.addView(PlentyUi.text(this, getString(R.string.w_loading), 1.1f, ink, bold = true))
            b.addView(android.widget.ProgressBar(this, null, android.R.attr.progressBarStyleHorizontal).apply {
                isIndeterminate = loadDone == 0
                max = loadTotal.coerceAtLeast(1)
                progress = loadDone
                progressTintList = android.content.res.ColorStateList.valueOf(PlentyTheme.buttonColor(this@MainActivity))
                contentDescription = getString(R.string.w_loading_progress, loadDone, loadTotal)
            }, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT).apply { topMargin = dp(10) })
            b.addView(PlentyUi.text(this, getString(R.string.w_loading_progress, loadDone, loadTotal), 0.85f, muted).apply { setPadding(0, dp(6), 0, 0) })
        } else {
            b.addView(PlentyUi.text(this, getString(R.string.w_no_weather_title), 1.1f, ink, bold = true))
            val failed = WeatherRepo.lastAttempts.filter { !it.ok }
            val why = failed.map { it.why }.distinct().firstOrNull()
            b.addView(PlentyUi.text(this, getString(R.string.w_no_weather) + (why?.let { "\n\n" + getString(R.string.w_no_weather_why, it) } ?: ""), 0.95f, muted).apply { setPadding(0, dp(6), 0, dp(10)) })
            b.addView(button(getString(R.string.w_try_again)) { load(force = true) })
            b.addView(button(getString(R.string.w_connection_check), main = false) { ConnectionCheck.show(this, place) },
                LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT).apply { topMargin = dp(8) })
        }
        gap(col, b)
    }

    private fun problemsNote(w: Weather): View? {
        if (w.problems.isEmpty()) return null
        return PlentyUi.text(this, "Couldn't reach ${w.problems.joinToString(", ")} just now. Showing the last weather from there. Pull down to try again, or tap here for a connection check.", 0.85f, muted).apply {
            setPadding(dp(4), 0, dp(4), 0)
            setOnClickListener { ConnectionCheck.show(this@MainActivity, place) }
        }
    }

    private fun warningBanner(wr: Warning): View {
        val major = wr.level == "major" || wr.kind == "cyclone"
        val bg = if (major) 0xFFFFD9CF.toInt() else 0xFFFFE7A3.toInt()
        val fg = if (major) 0xFF6B1606.toInt() else 0xFF4A3500.toInt()
        return LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            background = PlentyUi.rounded(this@MainActivity, bg, 18)
            setPadding(dp(14), dp(12), dp(14), dp(12))
            addView(PlentyUi.text(this@MainActivity, wr.short, 1f, fg, bold = true))
            val until = wr.expires?.let { "until " + Words.time(this@MainActivity, it, zone) } ?: ""
            addView(PlentyUi.text(this@MainActivity, listOf(wr.title.takeIf { it != wr.short }, until).filter { !it.isNullOrBlank() }.joinToString(" · "), 0.88f, fg))
            setOnClickListener { tab = ALERTS; bottomBar.select(ALERTS); draw() }
            contentDescription = "Warning: ${wr.title}. Opens Alerts."
        }
    }

    private fun nextHour(w: Weather): View? {
        val q = w.nextHour.filter { it.at >= System.currentTimeMillis() - 15 * 60_000 }.take(5)
        if (q.isEmpty()) return null
        val b = box()
        val first = q.firstOrNull { it.rainMm >= 0.1 }
        val title = when {
            first == null -> "No rain in the next hour"
            first.at <= System.currentTimeMillis() + 5 * 60_000 -> "Raining now"
            else -> "Rain from about ${Words.time(this, first.at, zone)}"
        }
        b.addView(heading(getString(R.string.w_next_hour), title, null))
        val max = (q.maxOf { it.rainMm }).coerceAtLeast(1.0)
        val bars = LinearLayout(this).apply { orientation = LinearLayout.HORIZONTAL; gravity = Gravity.BOTTOM }
        q.forEach { r ->
            val h = (dp(44) * (r.rainMm / max)).toInt().coerceAtLeast(dp(3))
            bars.addView(View(this).apply { background = PlentyUi.rounded(this@MainActivity, PlentyTheme.buttonColor(this@MainActivity), 4) },
                LinearLayout.LayoutParams(0, h, 1f).apply { marginStart = dp(3); marginEnd = dp(3) })
        }
        b.addView(bars, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, dp(48)).apply { topMargin = dp(6) })
        val labels = LinearLayout(this).apply { orientation = LinearLayout.HORIZONTAL }
        listOf("Now", "+30 min", "+60 min").forEachIndexed { i, s ->
            labels.addView(PlentyUi.text(this, s, 0.75f, muted).apply { gravity = when (i) { 0 -> Gravity.START; 1 -> Gravity.CENTER; else -> Gravity.END } }, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
        }
        b.addView(labels)
        b.contentDescription = "$title. " + q.joinToString(", ") { "${Words.time(this, it.at, zone)} ${units.rain(it.rainMm)}" }
        return b
    }

    private fun next24(w: Weather): View {
        val b = box()
        b.addView(heading(getString(R.string.w_next_24), getString(R.string.w_hourly)) { tab = HOURLY; bottomBar.select(HOURLY); draw() })
        val scroll = HorizontalScrollView(this).apply { isHorizontalScrollBarEnabled = false }
        val row = LinearLayout(this).apply { orientation = LinearLayout.HORIZONTAL }
        w.hours.take(24).forEachIndexed { i, h ->
            val cell = LinearLayout(this).apply {
                orientation = LinearLayout.VERTICAL; gravity = Gravity.CENTER_HORIZONTAL
                setPadding(dp(6), dp(6), dp(6), dp(2))
                contentDescription = "${if (i == 0) "Now" else Words.hour(this@MainActivity, h.at, zone)}: ${units.temp(h.tempC)}, ${Words.condition(h.code, h.isNight)}, ${h.rainChance ?: 0}% rain"
            }
            cell.addView(PlentyUi.text(this, if (i == 0) "Now" else Words.hour(this, h.at, zone), 0.8f, muted))
            cell.addView(ImageView(this).apply { setImageDrawable(ConditionIcon(h.code, h.isNight, PlentyTheme.isDark(this@MainActivity))) }, LinearLayout.LayoutParams(dp(30), dp(30)).apply { topMargin = dp(4); bottomMargin = dp(4) })
            cell.addView(PlentyUi.text(this, units.temp(h.tempC), 1.05f, ink, bold = true))
            cell.addView(PlentyUi.text(this, (h.rainChance ?: 0).let { if (it >= 5) "$it%" else " " }, 0.8f, accent, bold = true))
            row.addView(cell, LinearLayout.LayoutParams(dp(58), ViewGroup.LayoutParams.WRAP_CONTENT))
        }
        scroll.addView(row)
        b.addView(scroll)
        return b
    }

    private fun next7(w: Weather): View {
        val b = box()
        b.addView(heading(getString(R.string.w_next_7), getString(R.string.w_14_days)) { tab = WEEK; bottomBar.select(WEEK); draw() })
        val days = w.days.take(7)
        val lo = days.mapNotNull { it.minC }.minOrNull() ?: 0.0
        val hi = days.mapNotNull { it.maxC }.maxOrNull() ?: 1.0
        days.forEachIndexed { i, d -> b.addView(dayRow(d, i == 0, lo, hi)) }
        return b
    }

    private fun dayRow(d: Day, first: Boolean, lo: Double, hi: Double): View {
        val row = LinearLayout(this).apply {
            orientation = LinearLayout.HORIZONTAL; gravity = Gravity.CENTER_VERTICAL
            minimumHeight = dp(44)
            contentDescription = "${if (first) "Today" else Words.weekday(d.date, zone, long = true)}: ${Words.condition(d.code)}, low ${units.temp(d.minC)}, high ${units.temp(d.maxC)}, ${d.rainChance ?: 0}% chance of rain"
        }
        row.addView(PlentyUi.text(this, if (first) "Today" else Words.weekday(d.date, zone), 0.95f, ink, bold = true), LinearLayout.LayoutParams(dp(64), ViewGroup.LayoutParams.WRAP_CONTENT))
        row.addView(ImageView(this).apply { setImageDrawable(ConditionIcon(d.code, false, PlentyTheme.isDark(this@MainActivity))) }, LinearLayout.LayoutParams(dp(26), dp(26)))
        row.addView(PlentyUi.text(this, (d.rainChance ?: 0).let { if (it >= 5) "$it%" else "" }, 0.85f, accent, bold = true).apply { gravity = Gravity.CENTER }, LinearLayout.LayoutParams(dp(44), ViewGroup.LayoutParams.WRAP_CONTENT))
        row.addView(PlentyUi.text(this, units.temp(d.minC), 0.9f, muted).apply { gravity = Gravity.END }, LinearLayout.LayoutParams(dp(36), ViewGroup.LayoutParams.WRAP_CONTENT))
        row.addView(RangeBar(this, lo, hi, d.minC, d.maxC), LinearLayout.LayoutParams(0, dp(6), 1f).apply { marginStart = dp(8); marginEnd = dp(8) })
        row.addView(PlentyUi.text(this, units.temp(d.maxC), 0.95f, ink, bold = true), LinearLayout.LayoutParams(dp(36), ViewGroup.LayoutParams.WRAP_CONTENT))
        return row
    }

    private fun tiles(w: Weather): View {
        val grid = LinearLayout(this).apply { orientation = LinearLayout.VERTICAL }
        val made = prefs.tiles.mapNotNull { tile(it, w) }
        made.chunked(2).forEachIndexed { r, pair ->
            val row = LinearLayout(this).apply { orientation = LinearLayout.HORIZONTAL }
            pair.forEachIndexed { i, v ->
                row.addView(v, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.MATCH_PARENT, 1f).apply { if (i == 1) marginStart = dp(10) })
            }
            if (pair.size == 1) row.addView(View(this), LinearLayout.LayoutParams(0, 1, 1f).apply { marginStart = dp(10) })
            grid.addView(row, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT).apply { if (r > 0) topMargin = dp(10) })
        }
        return grid
    }

    /** One detail tile, or null when no source has that for this place (it's left out, not shown empty). */
    private fun tile(id: String, w: Weather): View? {
        val n = w.now
        val d = w.days.firstOrNull()
        val (title, value, sub, fill) = when (id) {
            Tiles.WIND -> {
                if (n?.windKmh == null) return null
                Quad("Wind", "${units.wind(n.windKmh)} ${n.windPoint ?: n.windFrom?.let(Geo::compass) ?: ""}".trim(),
                    n.gustKmh?.let { "Gusts ${units.wind(it)}" } ?: "", (n.windKmh / 80).toFloat())
            }
            Tiles.RAIN -> {
                if (d == null) return null
                Quad("Rain", units.rainRange(d.rainMinMm, d.rainMaxMm).ifBlank { "None" },
                    listOfNotNull(d.rainChance?.let { "$it% chance today" }, n?.rainSince9amMm?.let { "${units.rain(it)} since 9 am" }).joinToString(" · "),
                    ((d.rainChance ?: 0) / 100f))
            }
            Tiles.AIR -> {
                val a = w.air ?: return null
                val i = a.index ?: return null
                Quad("Air quality", "$i · ${Words.air(i)}", a.pm25?.let { "PM2.5 ${it.roundToInt()} µg/m³" } ?: "", (i / 200f))
            }
            Tiles.HUMIDITY -> {
                val h = n?.humidity ?: return null
                Quad("Humidity", "$h%", n.dewPointC?.let { "Dew point ${units.temp(it)}" } ?: "", h / 100f)
            }
            Tiles.UV -> {
                val uv = d?.uvMax ?: return null
                val protect = if (d.sunProtectFrom != null && d.sunProtectTo != null) "Protect ${Words.time(this, d.sunProtectFrom, zone)}–${Words.time(this, d.sunProtectTo, zone)}" else ""
                Quad("UV index", "${uv.roundToInt()} · ${Words.uv(uv)}", protect, (uv / 12).toFloat())
            }
            Tiles.VISIBILITY -> {
                val v = n?.visibilityKm ?: return null
                Quad("Visibility", units.distance(v), if (v >= 10) "Clear" else if (v >= 4) "Some haze" else "Poor", (v / 10).toFloat())
            }
            Tiles.PRESSURE -> {
                val p = n?.pressureHpa ?: return null
                Quad("Pressure", units.pressure(p), "", ((p - 980) / 60).toFloat())
            }
            Tiles.FEELS -> {
                val f = n?.feelsC ?: return null
                val diff = f - (n.tempC ?: f)
                Quad("Feels like", units.temp(f), when {
                    diff > 2 -> "Humidity makes it warmer"
                    diff < -2 -> "Wind makes it cooler"
                    else -> "About the same as it is"
                }, ((f + 5) / 50).toFloat())
            }
            Tiles.SUN -> {
                val rise = d?.sunrise
                val set = d?.sunset
                if (rise == null || set == null) return null
                val hours = (set - rise) / 3_600_000.0
                Quad("Sunrise and sunset", Words.time(this, set, zone), "Sunrise ${Words.time(this, rise, zone)} · ${hours.toInt()} h ${((hours % 1) * 60).roundToInt()} min of light",
                    ((System.currentTimeMillis() - rise).toFloat() / (set - rise)).coerceIn(0f, 1f))
            }
            Tiles.MOON -> {
                val age = Words.moonAge(System.currentTimeMillis())
                Quad("Moon", Words.moonName(age), "${Words.moonLit(age)}% lit", Words.moonLit(age) / 100f)
            }
            Tiles.FIRE -> {
                val f = d?.fireDanger ?: return null
                Quad("Fire danger", f, "From BOM", when (f.lowercase()) {
                    "catastrophic" -> 1f; "extreme" -> 0.85f; "high" -> 0.55f; "moderate" -> 0.3f; else -> 0.1f
                })
            }
            Tiles.POLLEN -> {
                val a = w.air ?: return null
                val g = a.pollenGrass
                val t = a.pollenTree
                if (g == null && t == null) return null
                Quad("Pollen", Words.pollen(listOfNotNull(g, t, a.pollenWeed).maxOrNull()), "Grass ${Words.pollen(g)} · trees ${Words.pollen(t)}", ((listOfNotNull(g, t).maxOrNull() ?: 0.0) / 200).toFloat())
            }
            else -> return null
        }
        val b = box(18)
        b.minimumHeight = dp(104)
        b.addView(PlentyUi.text(this, title, 0.8f, muted, bold = true))
        b.addView(PlentyUi.text(this, value, 1.25f, ink, bold = true).apply { setPadding(0, dp(2), 0, dp(6)); maxLines = 2; ellipsize = TextUtils.TruncateAt.END })
        b.addView(Meter(this, fill.coerceIn(0f, 1f)), LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, dp(5)))
        if (sub.isNotBlank()) b.addView(PlentyUi.text(this, sub, 0.8f, muted).apply { setPadding(0, dp(6), 0, 0) })
        b.contentDescription = "$title: $value. $sub"
        b.isFocusable = true
        return b
    }

    private data class Quad(val a: String, val b: String, val c: String, val d: Float)

    // ---------------------------------------------------------------- Hourly

    private fun hourly(col: LinearLayout) {
        val w = weather?.takeIf { !it.isEmpty } ?: return loadingNote(col)
        val b = box()
        val chips = LinearLayout(this).apply { orientation = LinearLayout.HORIZONTAL }
        listOf("temp" to "Temp and rain", "wind" to "Wind", "uv" to "UV", "humidity" to "Humidity", "feels" to "Feels like").forEach { (id, label) ->
            val on = id == hourlyMetric
            chips.addView(PlentyUi.text(this, label, 0.85f, if (on) PlentyTheme.onColor(PlentyTheme.buttonColor(this)) else ink, bold = on).apply {
                // looks 36dp tall, takes taps over 48dp
                // the background first: an inset background brings its own padding, which would take the words' room
                background = android.graphics.drawable.InsetDrawable(
                    PlentyUi.rounded(this@MainActivity, if (on) PlentyTheme.buttonColor(this@MainActivity) else PlentyTheme.mix(card, ink, 0.07f), 18), 0, dp(6), 0, dp(6),
                )
                minHeight = dp(48); gravity = Gravity.CENTER; setPadding(dp(14), 0, dp(14), 0)
                setOnClickListener { hourlyMetric = id; draw() }
                contentDescription = label
                isSelected = on
                ViewCompat.setStateDescription(this, if (on) getString(R.string.w_showing) else null)
            }, LinearLayout.LayoutParams(ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT).apply { marginEnd = dp(6) })
        }
        b.addView(HorizontalScrollView(this).apply { isHorizontalScrollBarEnabled = false; addView(chips) })
        b.addView(HourlyChart(this, w.hours.take(24), hourlyMetric, units, zone), LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, dp(150)).apply { topMargin = dp(10) })
        gap(col, b)
        val list = box()
        w.hours.forEachIndexed { i, h ->
            if (i > 0) list.addView(View(this).apply { setBackgroundColor(ink); alpha = 0.08f }, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, 1))
            val r = LinearLayout(this).apply {
                orientation = LinearLayout.HORIZONTAL; gravity = Gravity.CENTER_VERTICAL; minimumHeight = dp(48)
                contentDescription = "${Words.hour(this@MainActivity, h.at, zone)}: ${units.temp(h.tempC)}, ${Words.condition(h.code, h.isNight)}, ${h.rainChance ?: 0}% rain, wind ${units.wind(h.windKmh)}"
            }
            r.addView(PlentyUi.text(this, if (i == 0) "Now" else Words.hour(this, h.at, zone), 0.9f, ink, bold = true), LinearLayout.LayoutParams(dp(58), ViewGroup.LayoutParams.WRAP_CONTENT))
            r.addView(ImageView(this).apply { setImageDrawable(ConditionIcon(h.code, h.isNight, PlentyTheme.isDark(this@MainActivity))) }, LinearLayout.LayoutParams(dp(26), dp(26)))
            r.addView(PlentyUi.text(this, units.temp(h.tempC), 1f, ink, bold = true).apply { gravity = Gravity.CENTER }, LinearLayout.LayoutParams(dp(48), ViewGroup.LayoutParams.WRAP_CONTENT))
            r.addView(PlentyUi.text(this, "${h.rainChance ?: 0}%" + (h.rainMm?.takeIf { it >= 0.1 && !units.rain(it).startsWith("0.00") }?.let { " · ${units.rain(it)}" } ?: ""), 0.85f, accent, bold = true), LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
            r.addView(PlentyUi.text(this, listOfNotNull(h.windKmh?.let { units.wind(it) + " " + (h.windFrom?.let(Geo::compass) ?: "") }, h.uv?.takeIf { it >= 1 }?.let { "UV ${it.roundToInt()}" }, h.humidity?.let { "$it%" }).joinToString(" · ").trim(), 0.8f, muted).apply { gravity = Gravity.END })
            list.addView(r)
        }
        gap(col, list)
    }

    // ---------------------------------------------------------------- Week

    private fun week(col: LinearLayout) {
        val w = weather?.takeIf { !it.isEmpty } ?: return loadingNote(col)
        val lo = w.days.mapNotNull { it.minC }.minOrNull() ?: 0.0
        val hi = w.days.mapNotNull { it.maxC }.maxOrNull() ?: 1.0
        w.days.forEachIndexed { i, d ->
            val b = box()
            val row = dayRow(d, i == 0, lo, hi)
            b.addView(row)
            if (i == openDay) b.addView(dayDetail(d))
            b.setOnClickListener { openDay = if (openDay == i) -1 else i; draw() }
            // a screen reader hears whether the day is open
            ViewCompat.setStateDescription(b, getString(if (i == openDay) R.string.w_day_open else R.string.w_day_closed))
            gap(col, b, 8)
        }
        if (w.days.any { it.source == "Models" }) gap(col, PlentyUi.text(this, getString(R.string.w_week_note), 0.8f, muted).apply { gravity = Gravity.CENTER }, 14)
    }

    private fun dayDetail(d: Day): View {
        val v = LinearLayout(this).apply { orientation = LinearLayout.VERTICAL; setPadding(0, dp(8), 0, dp(4)) }
        (d.text ?: d.short)?.let { v.addView(PlentyUi.text(this, it, 0.92f, ink).apply { setLineSpacing(0f, 1.15f) }) }
        val facts = listOfNotNull(
            units.rainRange(d.rainMinMm, d.rainMaxMm).takeIf { it.isNotBlank() }?.let { "Rain" to it },
            d.rainChance?.let { "Chance" to "$it%" },
            d.windKmh?.let { "Wind" to (units.wind(it) + " " + (d.windFrom?.let(Geo::compass) ?: "")).trim() },
            d.uvMax?.let { "UV" to "${it.roundToInt()} · ${Words.uv(it)}" },
            if (d.humidityMin != null && d.humidityMax != null) "Humidity" to "${d.humidityMin}–${d.humidityMax}%" else null,
            if (d.sunrise != null && d.sunset != null) "Sun" to "${Words.time(this, d.sunrise, zone)} – ${Words.time(this, d.sunset, zone)}" else null,
            d.fireDanger?.let { "Fire danger" to it },
        )
        facts.chunked(3).forEach { three ->
            val row = LinearLayout(this).apply { orientation = LinearLayout.HORIZONTAL }
            three.forEach { (k, value) ->
                val c = LinearLayout(this).apply {
                    orientation = LinearLayout.VERTICAL
                    background = PlentyUi.rounded(this@MainActivity, PlentyTheme.mix(card, ink, 0.05f), 12)
                    setPadding(dp(10), dp(8), dp(10), dp(8))
                    addView(PlentyUi.text(this@MainActivity, k, 0.75f, muted, bold = true))
                    addView(PlentyUi.text(this@MainActivity, value, 0.9f, ink, bold = true))
                }
                row.addView(c, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.MATCH_PARENT, 1f).apply { marginEnd = dp(6) })
            }
            repeat(3 - three.size) { row.addView(View(this), LinearLayout.LayoutParams(0, 1, 1f).apply { marginEnd = dp(6) }) }
            v.addView(row, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT).apply { topMargin = dp(8) })
        }
        v.addView(PlentyUi.text(this, if (d.source == "BOM") "BOM forecast" else "Weather models (${OpenMeteo.models.firstOrNull { it.first == prefs.model }?.second ?: "Open-Meteo"})", 0.75f, muted).apply { setPadding(0, dp(8), 0, 0) })
        return v
    }

    // ---------------------------------------------------------------- Radar

    private fun drawRadar(p: Place) {
        if (prefs.srcRadar != WeatherPrefs.BOM || !p.inAustralia) {
            val col = column()
            val b = box()
            b.addView(PlentyUi.text(this, getString(R.string.w_radar_off_title), 1.1f, ink, bold = true))
            b.addView(PlentyUi.text(this, getString(if (!p.inAustralia) R.string.w_radar_outside else R.string.w_radar_off), 0.95f, muted).apply { setPadding(0, dp(6), 0, 0) })
            gap(col, b)
            content.addView(scroller(col))
            return
        }
        val r = radar ?: RadarPanel(this).also { radar = it }
        (r.view.parent as? ViewGroup)?.removeView(r.view)
        content.addView(r.view, FrameLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT))
        r.show(p, zone)
        r.resume()
    }

    // ---------------------------------------------------------------- Alerts

    private fun alerts(col: LinearLayout) {
        val w = weather
        val p = place ?: return
        if (prefs.srcWarnings != WeatherPrefs.BOM || !p.inAustralia) {
            val b = box()
            b.addView(PlentyUi.text(this, getString(R.string.w_no_warnings_source), 0.95f, muted))
            gap(col, b)
        } else if (w == null) {
            return loadingNote(col)
        } else if (w.warnings.isEmpty()) {
            val b = box()
            b.addView(PlentyUi.text(this, getString(R.string.w_no_warnings), 1.05f, ink, bold = true))
            b.addView(PlentyUi.text(this, getString(R.string.w_no_warnings_text), 0.9f, muted).apply { setPadding(0, dp(4), 0, 0) })
            gap(col, b)
        } else {
            gap(col, PlentyUi.text(this, "${w.warnings.size} active for ${p.name} · from BOM", 0.9f, muted).apply { setPadding(dp(4), 0, 0, 0) })
            w.warnings.forEach { wr -> gap(col, warningCard(wr)) }
        }
        val n = box()
        n.addView(heading(getString(R.string.w_notify_title), getString(R.string.w_change)) {
            org.plentysoftware.settings.PlentySettingsScreen.open(this, WeatherSettingsActivity::class.java, WeatherSettingsActivity.NOTIFY)
        })
        n.addView(PlentyUi.text(this, listOfNotNull(
            if (prefs.notifyWarnings) "Warnings for your places" else null,
            if (prefs.notifyWarnings && prefs.urgentThroughDnd) "emergencies get through Do Not Disturb" else null,
            if (prefs.notifyRain) "rain starting soon" else null,
            if (prefs.dailyAt >= 0) "the day's forecast each morning" else null,
        ).joinToString(", ").ifBlank { "Nothing: notifications are off" }.replaceFirstChar { it.uppercase() }, 0.9f, muted))
        gap(col, n, 16)
    }

    private fun warningCard(wr: Warning): View {
        val major = wr.level == "major" || wr.kind == "cyclone"
        val b = box()
        val head = LinearLayout(this).apply { orientation = LinearLayout.HORIZONTAL; gravity = Gravity.CENTER_VERTICAL }
        val tagBg = if (major) 0xFFD9361F.toInt() else 0xFFF5B82E.toInt()
        head.addView(PlentyUi.text(this, Words.warningKind(wr.kind).uppercase(), 0.72f, if (major) Color.WHITE else 0xFF3A2A00.toInt(), bold = true).apply {
            background = PlentyUi.rounded(this@MainActivity, tagBg, 8); setPadding(dp(8), dp(3), dp(8), dp(3))
        })
        head.addView(View(this), LinearLayout.LayoutParams(0, 1, 1f))
        wr.phase?.let { head.addView(PlentyUi.text(this, it.replaceFirstChar { c -> c.uppercase() }, 0.75f, muted)) }
        b.addView(head)
        b.addView(PlentyUi.text(this, wr.title, 1.05f, ink, bold = true).apply { setPadding(0, dp(8), 0, dp(2)) })
        b.addView(PlentyUi.text(this, listOfNotNull(wr.issued?.let { "Issued ${Words.weekday(it, zone)} ${Words.time(this, it, zone)}" }, wr.expires?.let { "until ${Words.weekday(it, zone)} ${Words.time(this, it, zone)}" }).joinToString(" · "), 0.82f, muted))
        val body = PlentyUi.text(this, "", 0.9f, ink).apply { setPadding(0, dp(10), 0, 0); setLineSpacing(0f, 1.15f); visibility = View.GONE }
        b.addView(body)
        val more = PlentyUi.text(this, getString(R.string.w_read_warning), 0.9f, accent, bold = true).apply { minHeight = dp(48); gravity = Gravity.CENTER_VERTICAL }
        b.addView(more)
        fun showText(t: String?) {
            body.text = t ?: getString(R.string.w_warning_text_failed)
            body.visibility = View.VISIBLE
            more.text = getString(R.string.w_hide_warning)
        }
        if (openWarnings.containsKey(wr.id)) showText(openWarnings[wr.id])
        val toggle = View.OnClickListener {
            if (body.visibility == View.VISIBLE) {
                body.visibility = View.GONE; more.text = getString(R.string.w_read_warning); openWarnings.remove(wr.id)
            } else if (openWarnings.containsKey(wr.id)) showText(openWarnings[wr.id]) else {
                more.text = getString(R.string.w_loading)
                work.execute {
                    val t = runCatching { WeatherRepo.warningText(wr.id) }.getOrNull()
                    runOnUiThread { openWarnings[wr.id] = t; showText(t) }
                }
            }
        }
        more.setOnClickListener(toggle)
        b.setOnClickListener(toggle)
        ViewCompat.setAccessibilityHeading(head, false)
        return b
    }

    override fun onRequestPermissionsResult(requestCode: Int, permissions: Array<String>, grantResults: IntArray) {
        super.onRequestPermissionsResult(requestCode, permissions, grantResults)
        if (permissions.contains(Manifest.permission.ACCESS_COARSE_LOCATION)) refreshMyLocation()
    }

    companion object {
        const val TODAY = "today"
        const val HOURLY = "hourly"
        const val WEEK = "week"
        const val RADAR = "radar"
        const val ALERTS = "alerts"
        const val EXTRA_TAB = "tab"
        const val EXTRA_PLACE = "place"
    }
}
