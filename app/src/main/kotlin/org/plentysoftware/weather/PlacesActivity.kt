package org.plentysoftware.weather

import android.Manifest
import android.content.ClipboardManager
import android.content.Context
import android.os.Bundle
import android.text.InputType
import android.view.Gravity
import android.view.View
import android.view.ViewGroup
import android.widget.EditText
import android.widget.FrameLayout
import android.widget.ImageView
import android.widget.LinearLayout
import android.widget.ScrollView
import androidx.appcompat.app.AlertDialog
import org.fossify.commons.extensions.getProperBackgroundColor
import org.fossify.commons.extensions.getProperTextColor
import org.fossify.commons.extensions.setNavigationBarAppearance
import org.fossify.commons.extensions.setStatusBarAppearance
import org.fossify.commons.extensions.toast
import org.osmdroid.events.MapEventsReceiver
import org.osmdroid.tileprovider.tilesource.TileSourceFactory
import org.osmdroid.util.GeoPoint
import org.osmdroid.views.MapView
import org.osmdroid.views.overlay.MapEventsOverlay
import org.plentysoftware.theme.PlentyTheme
import org.plentysoftware.ui.PlentyDialogs
import org.plentysoftware.ui.PlentyTopBar
import org.plentysoftware.ui.PlentyUi
import java.util.concurrent.Executors

/** Your places: reorder, remove, search for more, use your location, pick on a map, or paste a link. */
class PlacesActivity : WeatherBaseActivity() {
    private val work = Executors.newSingleThreadExecutor()
    private lateinit var top: PlentyTopBar
    private lateinit var list: LinearLayout
    private var query = ""
    private var results: List<Place> = emptyList()
    private var searching = false
    private var searchId = 0

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        val root = LinearLayout(this).apply { orientation = LinearLayout.VERTICAL }
        top = PlentyTopBar(this)
        top.setTitle(getString(R.string.w_places))
        top.showBack { finish() }
        top.enableSearch(getString(R.string.w_search_hint)) { q -> query = q.trim(); search() }
        list = LinearLayout(this).apply { orientation = LinearLayout.VERTICAL; setPadding(dp(14), dp(14), dp(14), dp(24)) }
        root.addView(top)
        root.addView(ScrollView(this).apply { addView(list) }, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, 0, 1f))
        setContentView(root)
        androidx.core.view.WindowCompat.setDecorFitsSystemWindows(window, false)
        androidx.core.view.ViewCompat.setOnApplyWindowInsetsListener(list) { v, insets ->
            v.setPadding(v.paddingLeft, v.paddingTop, v.paddingRight, insets.getInsets(androidx.core.view.WindowInsetsCompat.Type.navigationBars()).bottom + dp(24))
            insets
        }
        if (intent.getBooleanExtra(EXTRA_MINE, false) && savedInstanceState == null) useMyLocation()
    }

    override fun onResume() {
        super.onResume()
        top.colour()
        window.setStatusBarAppearance(PlentyTheme.shownBarColor(this))
        window.setNavigationBarAppearance(getProperBackgroundColor())
        list.rootView.setBackgroundColor(getProperBackgroundColor())
        draw()
    }

    override fun onDestroy() {
        super.onDestroy()
        work.shutdown()
    }

    private fun dp(v: Int) = PlentyUi.dp(this, v)
    private val text get() = getProperTextColor()
    private val muted get() = PlentyTheme.mix(text, getProperBackgroundColor(), 0.4f)
    private val card get() = PlentyUi.cardColor(this)

    private fun draw() {
        list.removeAllViews()
        if (query.length >= 2) {
            label(if (searching) getString(R.string.w_searching) else if (results.isEmpty()) getString(R.string.w_no_results) else getString(R.string.w_results))
            val box = group()
            results.forEach { p -> box.addView(row(p.name, p.area, R.drawable.w_ic_place) { add(p) }) }
            list.addView(box)
            return
        }
        val places = Places.all(this)
        if (places.isNotEmpty()) {
            val box = group()
            places.forEachIndexed { i, p ->
                val r = row(p.name, if (p.mine) getString(R.string.w_my_location_detail) else p.area.ifBlank { Geo.describe(p.lat, p.lon) },
                    if (p.mine) R.drawable.w_ic_my_location else R.drawable.w_ic_place) {
                    WeatherPrefs(this).selected = i
                    finish()
                }
                if (i > 0) r.addView(small(R.drawable.w_ic_up, "Move ${p.name} up") { Places.move(this, i, i - 1); fixSelected(); draw() })
                if (i < places.size - 1) r.addView(small(R.drawable.w_ic_down, "Move ${p.name} down") { Places.move(this, i, i + 1); fixSelected(); draw() })
                r.addView(small(org.fossify.commons.R.drawable.ic_delete_vector, "Remove ${p.name}") { remove(p) })
                box.addView(r)
            }
            list.addView(box)
        }
        label(getString(R.string.w_add_place))
        val add = group()
        if (places.none { it.mine }) add.addView(row(getString(R.string.w_use_my_location), null, R.drawable.w_ic_my_location, tile = true) { useMyLocation() })
        add.addView(row(getString(R.string.w_pick_on_map), null, R.drawable.w_ic_map, tile = true) { pickOnMap() })
        add.addView(row(getString(R.string.w_from_plenty_maps), null, R.drawable.w_ic_import, tile = true) { fromPlentyMaps() })
        add.addView(row(getString(R.string.w_paste_place), null, R.drawable.w_ic_link, tile = true) { pastePlace() })
        list.addView(add)
        list.addView(PlentyUi.text(this, getString(R.string.w_places_note), 0.82f, muted).apply { setPadding(dp(6), dp(12), dp(6), 0) })
    }

    private fun fixSelected() {
        WeatherPrefs(this).selected = 0
    }

    private fun label(s: String) = list.addView(PlentyUi.text(this, s, 0.9f, PlentyTheme.textAccent(this), bold = true).apply {
        setPadding(dp(8), if (list.childCount == 0) 0 else dp(20), dp(8), dp(8))
        androidx.core.view.ViewCompat.setAccessibilityHeading(this, true)
    })

    private fun group() = LinearLayout(this).apply {
        orientation = LinearLayout.VERTICAL
        background = PlentyUi.rounded(this@PlacesActivity, card, 20, stroke = if (PlentyTheme.highContrast(this@PlacesActivity)) muted else 0)
        clipToOutline = true
    }

    private fun row(title: String, sub: String?, icon: Int, tile: Boolean = false, onClick: () -> Unit): LinearLayout {
        val r = LinearLayout(this).apply {
            orientation = LinearLayout.HORIZONTAL
            gravity = Gravity.CENTER_VERTICAL
            minimumHeight = dp(56)
            setPadding(dp(14), dp(8), dp(6), dp(8))
            isClickable = true; isFocusable = true
            val ripple = android.util.TypedValue()
            theme.resolveAttribute(android.R.attr.selectableItemBackground, ripple, true)
            foreground = getDrawable(ripple.resourceId)
            setOnClickListener { onClick() }
            contentDescription = listOfNotNull(title, sub).joinToString(", ")
        }
        val acc = PlentyTheme.buttonColor(this)
        r.addView(ImageView(this).apply {
            setImageResource(icon)
            imageTintList = android.content.res.ColorStateList.valueOf(if (tile) PlentyTheme.onColor(acc) else PlentyTheme.textAccent(this@PlacesActivity))
            if (tile) background = PlentyUi.rounded(this@PlacesActivity, acc, 9)
            setPadding(dp(7), dp(7), dp(7), dp(7))
            importantForAccessibility = View.IMPORTANT_FOR_ACCESSIBILITY_NO
        }, LinearLayout.LayoutParams(dp(36), dp(36)).apply { marginEnd = dp(14) })
        val words = LinearLayout(this).apply { orientation = LinearLayout.VERTICAL }
        words.addView(PlentyUi.text(this, title, 1f, text, bold = !tile))
        if (!sub.isNullOrBlank()) words.addView(PlentyUi.text(this, sub, 0.82f, muted))
        r.addView(words, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
        return r
    }

    private fun small(icon: Int, description: String, onClick: () -> Unit) =
        PlentyUi.iconButton(this, icon, description, muted) { onClick() }

    private fun search() {
        val q = query
        val id = ++searchId
        if (q.length < 2) {
            results = emptyList(); searching = false; draw(); return
        }
        searching = true
        draw()
        work.execute {
            Thread.sleep(350)
            if (id != searchId) return@execute
            val found = ArrayList<Place>()
            // BOM's places first (they come with BOM's own forecast areas), then the world's
            runCatching { Bom.search(q) }.getOrNull()?.take(8)?.forEach { f ->
                found.add(Place("", f.name, listOfNotNull(f.state, f.postcode).joinToString(" "), 0.0, 0.0, geohash = f.geohash))
            }
            runCatching { OpenMeteo.search(q) }.getOrNull()?.forEach { found.add(it) }
            val located = found.mapNotNull { p ->
                if (p.lat != 0.0 || p.lon != 0.0) p else locateBom(p)
            }.distinctBy { it.name.lowercase() + "|" + (it.lat * 20).toInt() + "|" + (it.lon * 20).toInt() }
            runOnUiThread {
                if (id != searchId) return@runOnUiThread
                searching = false
                results = located
                draw()
            }
        }
    }

    /** BOM's search gives a geohash, not a point: its location answer has the point. */
    private fun locateBom(p: Place): Place? = try {
        val o = org.json.JSONObject(Net.get("https://api.weather.bom.gov.au/v1/locations/${p.geohash!!.take(6)}")).optJSONObject("data")
        val lat = o?.optDoubleOrNull("latitude") ?: decode(p.geohash).first
        val lon = o?.optDoubleOrNull("longitude") ?: decode(p.geohash).second
        p.copy(lat = lat, lon = lon, timezone = o?.optStringOrNull("timezone"))
    } catch (_: Exception) {
        decode(p.geohash!!).let { (lat, lon) -> p.copy(lat = lat, lon = lon) }
    }

    /** The middle of a geohash. */
    private fun decode(g: String): Pair<Double, Double> {
        val base = "0123456789bcdefghjkmnpqrstuvwxyz"
        var latR = -90.0 to 90.0
        var lonR = -180.0 to 180.0
        var even = true
        g.forEach { ch ->
            val v = base.indexOf(ch).coerceAtLeast(0)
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

    private fun add(p: Place) {
        val added = Places.add(this, p)
        top.clearSearch()
        query = ""
        WeatherPrefs(this).selected = Places.all(this).indexOfFirst { it.id == added.id }.coerceAtLeast(0)
        toast(getString(R.string.w_added, added.name))
        finish()
    }

    private fun remove(p: Place) {
        PlentyDialogs.show(this, getString(R.string.w_remove_title, p.name), getString(R.string.w_remove_text), getString(R.string.w_remove), {
            Places.remove(this, p)
            fixSelected()
            org.plentysoftware.bin.PlentyBin.tellOnce(this)
            draw()
        }, getString(android.R.string.cancel))
    }

    private fun useMyLocation() {
        if (!Here.allowed(this)) {
            PlentyDialogs.show(this, getString(R.string.w_location_title), getString(R.string.w_location_why), getString(R.string.w_allow), {
                requestPermissions(arrayOf(Manifest.permission.ACCESS_COARSE_LOCATION), 7)
            }, getString(android.R.string.cancel))
            return
        }
        toast(R.string.w_finding)
        Here.find(this) { loc ->
            if (loc == null) {
                toast(R.string.w_location_failed); return@find
            }
            work.execute {
                val named = Here.name(this, loc.latitude, loc.longitude)
                val p = Places.add(this, Place(Places.MINE, named?.first ?: getString(R.string.w_my_location), named?.second ?: "", loc.latitude, loc.longitude, mine = true))
                runOnUiThread {
                    WeatherPrefs(this).selected = Places.all(this).indexOfFirst { it.id == p.id }.coerceAtLeast(0)
                    finish()
                }
            }
        }
    }

    override fun onRequestPermissionsResult(requestCode: Int, permissions: Array<out String>, grantResults: IntArray) {
        super.onRequestPermissionsResult(requestCode, permissions, grantResults)
        if (requestCode == 7) {
            if (Here.allowed(this)) useMyLocation() else toast(R.string.w_location_denied)
        }
    }

    private fun pickOnMap() {
        org.osmdroid.config.Configuration.getInstance().userAgentValue = Net.userAgent
        val frame = FrameLayout(this)
        var picked: GeoPoint? = null
        val map = MapView(this).apply {
            setTileSource(TileSourceFactory.MAPNIK)
            setMultiTouchControls(true)
            controller.setZoom(4.0)
            controller.setCenter(GeoPoint(-25.5, 134.0))
            contentDescription = "Map: tap the place you want"
        }
        val marker = org.osmdroid.views.overlay.Marker(map).apply { setAnchor(0.5f, 1f); infoWindow = null }
        map.overlays.add(MapEventsOverlay(object : MapEventsReceiver {
            override fun singleTapConfirmedHelper(p: GeoPoint): Boolean {
                picked = p
                marker.position = p
                if (!map.overlays.contains(marker)) map.overlays.add(marker)
                map.invalidate()
                return true
            }
            override fun longPressHelper(p: GeoPoint) = singleTapConfirmedHelper(p)
        }))
        frame.addView(map, FrameLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, dp(380)))
        val d = AlertDialog.Builder(this)
            .setTitle(R.string.w_pick_on_map)
            .setView(frame)
            .setPositiveButton(R.string.w_add) { _, _ ->
                val p = picked ?: return@setPositiveButton toast(R.string.w_tap_map_first)
                work.execute {
                    val named = Here.name(this, p.latitude, p.longitude)
                    runOnUiThread { add(Place("", named?.first ?: Geo.describe(p.latitude, p.longitude), named?.second ?: "", p.latitude, p.longitude)) }
                }
            }
            .setNegativeButton(android.R.string.cancel, null)
            .create()
        d.setOnDismissListener { map.onDetach() }
        d.show()
    }

    private fun fromPlentyMaps() {
        PlentyDialogs.show(this, getString(R.string.w_from_plenty_maps), getString(R.string.w_from_plenty_maps_how), getString(R.string.w_open_plenty_maps), {
            val i = packageManager.getLaunchIntentForPackage("org.plentysoftware.maps")
            if (i != null) startActivity(i) else toast(R.string.w_no_plenty_maps)
        }, getString(android.R.string.cancel))
    }

    private fun pastePlace() {
        val field = EditText(this).apply {
            hint = getString(R.string.w_paste_hint)
            inputType = InputType.TYPE_CLASS_TEXT or InputType.TYPE_TEXT_VARIATION_URI
            val clip = (getSystemService(Context.CLIPBOARD_SERVICE) as? ClipboardManager)?.primaryClip?.getItemAt(0)?.text?.toString()
            if (clip != null && Geo.parse(clip) != null) setText(clip)
        }
        val holder = FrameLayout(this).apply { setPadding(dp(20), dp(8), dp(20), 0); addView(field) }
        AlertDialog.Builder(this)
            .setTitle(R.string.w_paste_place)
            .setMessage(R.string.w_paste_text)
            .setView(holder)
            .setPositiveButton(R.string.w_add) { _, _ ->
                val point = Geo.parse(field.text.toString()) ?: return@setPositiveButton toast(R.string.w_paste_none)
                work.execute {
                    val named = Here.name(this, point.first, point.second)
                    runOnUiThread { add(Place("", named?.first ?: Geo.describe(point.first, point.second), named?.second ?: "", point.first, point.second)) }
                }
            }
            .setNegativeButton(android.R.string.cancel, null)
            .show()
    }

    companion object {
        const val EXTRA_MINE = "mine"
    }
}
