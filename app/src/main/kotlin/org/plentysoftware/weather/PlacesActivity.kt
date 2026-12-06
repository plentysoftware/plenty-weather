package org.plentysoftware.weather

import android.Manifest
import android.content.ClipboardManager
import android.content.Context
import android.os.Bundle
import android.text.InputType
import android.view.Gravity
import android.view.View
import android.view.ViewGroup
import android.widget.FrameLayout
import android.widget.ImageView
import android.widget.LinearLayout
import android.widget.ScrollView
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
import org.plentysoftware.ui.PlentyAlertBuilder
import org.plentysoftware.ui.PlentyListItem
import org.plentysoftware.ui.PlentyMenu
import org.plentysoftware.ui.steps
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
                // one ⋮ per place (Share, Move up, Move down, Remove): room for long names at every text size
                r.addView(small(org.fossify.commons.R.drawable.ic_three_dots_vector, getString(R.string.w_place_menu, p.name)) { v -> placeMenu(v, p, i, places.size) })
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

    private fun small(icon: Int, description: String, onClick: (View) -> Unit) =
        PlentyUi.iconButton(this, icon, description, muted) { onClick(it) }

    /** A place's ⋮ menu, in the Plenty menu look. */
    private fun placeMenu(anchor: View, p: Place, i: Int, count: Int) {
        val items = listOfNotNull(
            PlentyListItem(getString(R.string.w_share_place), getString(R.string.w_share_place_info), icon = org.fossify.commons.R.drawable.ic_share_vector) { PlaceShare.send(this, p) },
            if (i > 0) PlentyListItem(getString(R.string.w_move_up), icon = R.drawable.w_ic_up) { Places.move(this, i, i - 1); fixSelected(); draw() } else null,
            if (i < count - 1) PlentyListItem(getString(R.string.w_move_down), icon = R.drawable.w_ic_down) { Places.move(this, i, i + 1); fixSelected(); draw() } else null,
            PlentyListItem(getString(R.string.w_remove), icon = org.fossify.commons.R.drawable.ic_delete_vector, danger = true) { remove(p) },
        )
        PlentyMenu.show(anchor, items)
    }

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
            // BOM's places and the world's, asked at the same time; then each BOM place's point, all at once
            val pool = java.util.concurrent.Executors.newFixedThreadPool(6)
            try {
                val bom = pool.submit<List<Place>> {
                    runCatching { Bom.search(q) }.getOrNull()?.take(8)?.map { f ->
                        Place("", f.name, listOfNotNull(f.state, f.postcode).joinToString(" "), 0.0, 0.0, geohash = f.geohash)
                    }.orEmpty()
                }
                val world = pool.submit<List<Place>> { runCatching { OpenMeteo.search(q) }.getOrNull().orEmpty() }
                val bomPlaces = runCatching { bom.get(Net.CALL_SECONDS + 2, java.util.concurrent.TimeUnit.SECONDS) }.getOrNull().orEmpty()
                val located = bomPlaces.map { p -> pool.submit<Place?> { locateBom(p) } }
                    .mapNotNull { runCatching { it.get(Net.CALL_SECONDS + 2, java.util.concurrent.TimeUnit.SECONDS) }.getOrNull() }
                val all = (located + runCatching { world.get(Net.CALL_SECONDS + 2, java.util.concurrent.TimeUnit.SECONDS) }.getOrNull().orEmpty())
                    .distinctBy { it.name.lowercase() + "|" + (it.lat * 20).toInt() + "|" + (it.lon * 20).toInt() }
                runOnUiThread {
                    if (id != searchId) return@runOnUiThread
                    searching = false
                    results = all
                    draw()
                }
            } finally {
                pool.shutdownNow()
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

    private fun decode(g: String): Pair<Double, Double> = Geo.decodeGeohash(g)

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
        PlaceAdder.myLocation(this) { p -> chosen(p) }
    }

    /** A place was added (or was already here): show it. */
    private fun chosen(p: Place) {
        top.clearSearch()
        query = ""
        WeatherPrefs(this).selected = Places.all(this).indexOfFirst { it.id == p.id }.coerceAtLeast(0)
        toast(getString(R.string.w_added, p.name))
        finish()
    }

    override fun onRequestPermissionsResult(requestCode: Int, permissions: Array<String>, grantResults: IntArray) {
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
        PlentyAlertBuilder(this)
            .setTitle(R.string.w_pick_on_map)
            .setView(frame)
            .setPositiveButton(R.string.w_add) { _, _ ->
                val p = picked ?: return@setPositiveButton toast(R.string.w_tap_map_first)
                work.execute {
                    val named = PlaceAdder.timed(6_000) { Here.named(this, p.latitude, p.longitude) }
                    runOnUiThread { add(Place("", named?.first ?: Geo.describe(p.latitude, p.longitude), named?.second ?: "", p.latitude, p.longitude, geohash = named?.third)) }
                }
            }
            .setNegativeButton(android.R.string.cancel, null)
            .setOnDismissListener { map.onDetach() }
            .show()
    }

    /**
     * Plenty Maps shares a saved place with Weather (Share › Weather): here's how, step by step, with a button that
     * opens Plenty Maps straight to its saved places.
     */
    private fun fromPlentyMaps() {
        val maps = PLENTY_MAPS.firstNotNullOfOrNull { packageManager.getLaunchIntentForPackage(it) }
        if (maps == null) {
            PlentyDialogs.show(this, getString(R.string.w_from_plenty_maps), getString(R.string.w_no_plenty_maps), getString(R.string.w_get_plenty_maps), {
                runCatching { startActivity(android.content.Intent(android.content.Intent.ACTION_VIEW, android.net.Uri.parse("https://apps.plentysoftware.org/maps/"))) }
            }, getString(android.R.string.cancel))
            return
        }
        PlentyDialogs.steps(
            this, getString(R.string.w_from_plenty_maps), getString(R.string.w_from_plenty_maps_intro),
            listOf(getString(R.string.w_from_plenty_maps_1), getString(R.string.w_from_plenty_maps_2), getString(R.string.w_from_plenty_maps_3)),
            getString(R.string.w_from_plenty_maps_note),
            getString(R.string.w_open_plenty_maps), { startActivity(maps.addFlags(android.content.Intent.FLAG_ACTIVITY_NEW_TASK)) },
            getString(android.R.string.cancel),
        )
    }

    private fun pastePlace() = PlaceAdder.paste(this) { p -> chosen(p) }

    companion object {
        const val EXTRA_MINE = "mine"
        /** Plenty Maps' app ids (the release and a debug build). */
        val PLENTY_MAPS = listOf("org.plentysoftware.maps", "org.plentysoftware.maps.debug")
    }
}
