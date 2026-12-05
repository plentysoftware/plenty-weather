package org.plentysoftware.weather

import android.app.Activity
import android.content.Intent
import android.net.Uri
import android.os.Bundle
import android.text.InputType
import android.widget.EditText
import android.widget.FrameLayout
import androidx.appcompat.app.AlertDialog
import org.plentysoftware.settings.ConnectPage
import org.plentysoftware.settings.PlentySettingsScreen
import org.plentysoftware.settings.SettingsPage
import org.plentysoftware.settings.SettingsRow
import org.plentysoftware.settings.SettingsSection
import org.plentysoftware.settings.SharedPages
import org.fossify.commons.extensions.toast
import org.plentysoftware.ui.PlentyUi
import org.plentysoftware.ui.showPlenty

/** Weather's settings: the same pages, names and order as every Plenty app, with Weather's own first. */
class WeatherSettingsActivity : WeatherBaseActivity() {
    private lateinit var screen: PlentySettingsScreen
    private val prefs by lazy { WeatherPrefs(this) }

    override fun onCreate(savedInstanceState: Bundle?) {
        // a deep link straight to one page (Alerts › Change opens Notification settings)
        intent.getStringExtra(EXTRA_PAGE)?.let { intent.putExtra(PlentySettingsScreen.EXTRA_PAGE, it) }
        super.onCreate(savedInstanceState)
        screen = PlentySettingsScreen(this, ::page) { row -> if (SharedPages.changesLook(row, this)) recreate() }
        screen.onCreate()
    }

    override fun onResume() {
        super.onResume()
        screen.onResume()
    }

    private fun s(id: Int) = getString(id)

    private fun s(id: Int, vararg args: Any) = getString(id, *args)

    override fun onRequestPermissionsResult(requestCode: Int, permissions: Array<String>, grantResults: IntArray) {
        super.onRequestPermissionsResult(requestCode, permissions, grantResults)
        if (::screen.isInitialized) screen.draw()
    }

    private fun page(id: String): SettingsPage? = when (id) {
        PlentySettingsScreen.MAIN -> main()
        SOURCES -> sources()
        UNITS -> units()
        TILES -> tiles()
        WIDGETS -> widgets()
        NOTIFY -> notify()
        PERMISSIONS -> permissions()
        ABOUT -> about()
        ConnectPage.ID -> ConnectPage.page(
            activity = this,
            kinds = listOf(WeatherSync.KIND_PLACES to s(R.string.w_sync_places), WeatherSync.KIND_SETTINGS to s(R.string.w_sync_settings)),
            syncNow = {
                toast(org.fossify.commons.R.string.plenty_connect_syncing)
                WeatherSync.maybeSync(this, force = true) { problem ->
                    runOnUiThread {
                        toast(problem ?: s(org.fossify.commons.R.string.plenty_connect_sync_done))
                        if (!isDestroyed) screen.draw()
                    }
                }
            },
            redraw = { screen.draw() },
        )
        else -> SharedPages.shared(this, id) { screen.draw() }
    }

    private fun main(): SettingsPage {
        SharedPages.issuesUrl = "$REPO/issues"
        return SharedPages.main(
            context = this,
            icon = R.drawable.w_ic_today,
            description = s(R.string.w_settings_desc),
            appSections = listOf(
                // Plenty Connect first in Weather (0.2.0): your places and settings, backed up and on every phone
                SettingsSection(
                    s(org.fossify.commons.R.string.plenty_section_connect), listOf(
                        SettingsRow.Page(s(org.fossify.commons.R.string.plenty_connect), org.fossify.commons.R.drawable.plenty_ic_sync, ConnectPage.ID, summary = { connectSummary() }),
                    )
                ),
                SettingsSection(
                    s(R.string.w_section_weather), listOf(
                        SettingsRow.Action(s(R.string.w_places), icon = R.drawable.w_ic_place, value = {
                            Places.all(this).size.let { resources.getQuantityString(R.plurals.w_n_places, it, it) }
                        }) { a -> a.startActivity(Intent(a, PlacesActivity::class.java)) },
                        SettingsRow.Page(s(R.string.w_sources), R.drawable.w_ic_sources, SOURCES, summary = { if (prefs.srcForecast == WeatherPrefs.BOM) "BOM" else "Open-Meteo" }),
                        SettingsRow.Page(s(R.string.w_units), R.drawable.w_ic_units, UNITS, summary = { Units.of(this).let { "°${it.temp.uppercase()}, ${unitName(it.wind)}, ${it.rain}" } }),
                        SettingsRow.Page(s(R.string.w_today_screen), R.drawable.w_ic_tiles, TILES, summary = { "${prefs.tiles.size} tiles" }),
                        SettingsRow.Page(s(R.string.w_widgets), R.drawable.w_ic_widget, WIDGETS, summary = { WeatherWidget.ids(this).size.let { if (it == 0) s(R.string.w_widgets_none_short) else resources.getQuantityString(R.plurals.w_n_widgets, it, it) } }),
                    )
                ),
            ),
            notificationRows = listOf(
                SettingsRow.Page(s(R.string.w_notification_settings), org.fossify.commons.R.drawable.plenty_ic_bell, NOTIFY, summary = {
                    if (prefs.notifyWarnings) "Warnings on" else "Warnings off"
                }),
            ),
            // Android's own notification settings live inside Notification settings, not here
            notifications = false,
            // shown at the top instead (above)
            connect = false,
            privacyRows = listOf(
                SettingsRow.Page(s(R.string.w_permissions), org.fossify.commons.R.drawable.plenty_ic_key, PERMISSIONS, summary = { Permissions.summary(this) }),
            ),
            extraHelp = listOf(
                SettingsRow.Action(s(R.string.w_connection_check), s(R.string.w_connection_check_info), icon = R.drawable.w_ic_sources) { a -> ConnectionCheck.show(a, Places.all(a).getOrNull(prefs.selected)) },
            ),
            helpUrl = "$REPO#readme",
            aboutPage = ABOUT,
        )
    }

    private fun unitName(u: String) = when (u) {
        Units.KMH -> "km/h"; Units.MS -> "m/s"; Units.KN -> "knots"; Units.MPH -> "mph"; Units.BFT -> "Beaufort"; else -> u
    }

    private fun sources() = SettingsPage(
        SOURCES, s(R.string.w_sources), R.drawable.w_ic_sources, s(R.string.w_sources_desc), listOf(
            SettingsSection(
                s(R.string.w_section_forecasts), listOf(
                    SettingsRow.Choice(s(R.string.w_src_forecast), s(R.string.w_src_forecast_info),
                        options = { listOf(WeatherPrefs.BOM to "BOM", WeatherPrefs.OM to "Open-Meteo") },
                        get = { prefs.srcForecast }, set = { prefs.srcForecast = it; refresh() }),
                    SettingsRow.Choice(s(R.string.w_src_model), s(R.string.w_src_model_info),
                        options = { OpenMeteo.models }, get = { prefs.model }, set = { prefs.model = it; refresh() }),
                )
            ),
            SettingsSection(
                s(R.string.w_section_now), listOf(
                    SettingsRow.Choice(s(R.string.w_src_now), s(R.string.w_src_now_info),
                        options = { listOf(WeatherPrefs.BOM to "Nearest BOM station", WeatherPrefs.OM to "Open-Meteo") },
                        get = { prefs.srcNow }, set = { prefs.srcNow = it; refresh() }),
                )
            ),
            SettingsSection(
                s(R.string.w_section_maps), listOf(
                    SettingsRow.Choice(s(R.string.w_src_radar), s(R.string.w_src_radar_info),
                        options = { listOf(WeatherPrefs.BOM to "BOM", "off" to "Off") }, get = { prefs.srcRadar }, set = { prefs.srcRadar = it }),
                    SettingsRow.Choice(s(R.string.w_src_warnings), s(R.string.w_src_warnings_info),
                        options = { listOf(WeatherPrefs.BOM to "BOM", "off" to "Off") }, get = { prefs.srcWarnings }, set = { prefs.srcWarnings = it; refresh() }),
                )
            ),
            SettingsSection(
                s(R.string.w_section_extras), listOf(
                    SettingsRow.Choice(s(R.string.w_src_air), s(R.string.w_src_air_info),
                        options = { listOf(WeatherPrefs.OM to "Open-Meteo", "off" to "Off") }, get = { prefs.srcAir }, set = { prefs.srcAir = it; refresh() }),
                )
            ),
            SettingsSection(
                s(R.string.w_section_open_meteo), listOf(
                    SettingsRow.Choice(s(R.string.w_om_mode), s(R.string.w_om_mode_info),
                        options = { listOf("public" to "Free service", "key" to "My API key", "own" to "My own server") },
                        get = { prefs.omMode }, set = { prefs.omMode = it; refresh() }),
                    SettingsRow.Action(s(R.string.w_om_key), s(R.string.w_om_key_info), value = { if (prefs.omKey.isBlank()) "None" else "Added" },
                        visible = { prefs.omMode == "key" }) { a -> edit(a, s(R.string.w_om_key), prefs.omKey, secret = true) { prefs.omKey = it; refresh() } },
                    SettingsRow.Action(s(R.string.w_om_server), s(R.string.w_om_server_info), value = { prefs.omServer.removePrefix("https://").ifBlank { "Not set" } },
                        visible = { prefs.omMode == "own" }) { a ->
                        edit(a, s(R.string.w_om_server), prefs.omServer.ifBlank { "https://" }, secret = false) { v ->
                            if (v.isNotBlank() && v != "https://" && !v.startsWith("https://")) toast(R.string.w_https_only) else { prefs.omServer = if (v == "https://") "" else v; refresh() }
                        }
                    },
                    SettingsRow.Note(s(R.string.w_sources_note)),
                )
            ),
        )
    )

    private fun units(): SettingsPage {
        val dflt = s(R.string.w_device_default)
        return SettingsPage(
            UNITS, s(R.string.w_units), R.drawable.w_ic_units, s(R.string.w_units_desc), listOf(
                SettingsSection(
                    null, listOf(
                        SettingsRow.Choice(s(R.string.w_unit_temp), null, options = { listOf(Units.DEFAULT to dflt, Units.C to "Celsius (°C)", Units.F to "Fahrenheit (°F)") },
                            get = { prefs.unitTemp }, set = { prefs.unitTemp = it; changed() }),
                        SettingsRow.Choice(s(R.string.w_unit_wind), null, options = { listOf(Units.DEFAULT to dflt, Units.KMH to "km/h", Units.MS to "m/s", Units.KN to "Knots", Units.MPH to "mph", Units.BFT to "Beaufort") },
                            get = { prefs.unitWind }, set = { prefs.unitWind = it; changed() }),
                        SettingsRow.Choice(s(R.string.w_unit_rain), null, options = { listOf(Units.DEFAULT to dflt, Units.MM to "Millimetres", Units.IN to "Inches") },
                            get = { prefs.unitRain }, set = { prefs.unitRain = it; changed() }),
                        SettingsRow.Choice(s(R.string.w_unit_pressure), null, options = { listOf(Units.DEFAULT to dflt, Units.HPA to "hPa", Units.INHG to "inHg", Units.MMHG to "mmHg") },
                            get = { prefs.unitPressure }, set = { prefs.unitPressure = it; changed() }),
                        SettingsRow.Choice(s(R.string.w_unit_distance), null, options = { listOf(Units.DEFAULT to dflt, Units.KM to "Kilometres", Units.MI to "Miles") },
                            get = { prefs.unitDistance }, set = { prefs.unitDistance = it; changed() }),
                    )
                ),
                SettingsSection(null, listOf(SettingsRow.Note(s(R.string.w_units_note)))),
            )
        )
    }

    private fun tiles(): SettingsPage {
        val names = mapOf(
            Tiles.WIND to "Wind", Tiles.RAIN to "Rain", Tiles.AIR to "Air quality", Tiles.HUMIDITY to "Humidity", Tiles.UV to "UV index",
            Tiles.VISIBILITY to "Visibility", Tiles.PRESSURE to "Pressure", Tiles.FEELS to "Feels like", Tiles.SUN to "Sunrise and sunset",
            Tiles.MOON to "Moon", Tiles.FIRE to "Fire danger", Tiles.POLLEN to "Pollen",
        )
        return SettingsPage(
            TILES, s(R.string.w_today_screen), R.drawable.w_ic_tiles, s(R.string.w_tiles_desc), listOf(
                SettingsSection(
                    s(R.string.w_section_tiles), Tiles.ALL.map { t ->
                        SettingsRow.Toggle(names[t] ?: t, info = when (t) {
                            Tiles.FIRE -> s(R.string.w_tile_fire_info)
                            Tiles.POLLEN -> s(R.string.w_tile_pollen_info)
                            else -> null
                        }, get = { t in prefs.tiles }, set = { on ->
                            prefs.tiles = if (on) Tiles.ALL.filter { it in prefs.tiles || it == t } else prefs.tiles.filter { it != t }
                        })
                    }
                ),
            )
        )
    }

    private fun widgets(): SettingsPage {
        val ids = WeatherWidget.ids(this)
        val rows = ArrayList<SettingsRow>()
        if (ids.isEmpty()) rows.add(SettingsRow.Note(s(R.string.w_widgets_none)))
        ids.forEachIndexed { i, id ->
            val place = WeatherWidget.placeFor(this, id)
            val style = if (WidgetPrefs.style(this, id) == WidgetPrefs.FORECAST) s(R.string.w_widget_forecast) else s(R.string.w_widget_compact)
            rows.add(SettingsRow.Action(s(R.string.w_widget_n, i + 1), value = { "${place?.name ?: "–"} · $style" }, icon = R.drawable.w_ic_widget) { a ->
                a.startActivity(Intent(a, WidgetSetupActivity::class.java).putExtra(android.appwidget.AppWidgetManager.EXTRA_APPWIDGET_ID, id))
            })
        }
        val canPin = android.os.Build.VERSION.SDK_INT >= 26 && runCatching { android.appwidget.AppWidgetManager.getInstance(this).isRequestPinAppWidgetSupported }.getOrDefault(false)
        rows.add(SettingsRow.Action(s(R.string.w_widget_add), s(R.string.w_widget_add_info), icon = R.drawable.w_ic_widget) { a ->
            if (canPin && android.os.Build.VERSION.SDK_INT >= 26) {
                android.appwidget.AppWidgetManager.getInstance(a).requestPinAppWidget(android.content.ComponentName(a, WeatherWidget::class.java), null, null)
            } else org.plentysoftware.ui.PlentyDialogs.show(a, s(R.string.w_widget_add), s(R.string.w_widgets_how), s(R.string.w_ok), {})
        })
        return SettingsPage(
            WIDGETS, s(R.string.w_widgets), R.drawable.w_ic_widget, s(R.string.w_widgets_desc), listOf(
                SettingsSection(s(R.string.w_section_your_widgets), rows),
                SettingsSection(
                    s(R.string.w_section_widget_updates), listOf(
                        SettingsRow.Choice(s(R.string.w_widget_every), s(R.string.w_widget_every_info),
                            options = { listOf(30 to "Every 30 minutes", 60 to "Every hour", 120 to "Every 2 hours", 180 to "Every 3 hours", 0 to "Only when Weather is opened") },
                            get = { WidgetPrefs.every(this) }, set = { WidgetPrefs.setEvery(this, it); WidgetWorker.schedule(this) }),
                        SettingsRow.Action(s(R.string.w_widget_update_now), value = { null }) { _ ->
                            WidgetWorker.now(this)
                            toast(R.string.w_widget_updating)
                        },
                    )
                ),
                SettingsSection(null, listOf(SettingsRow.Note(s(R.string.w_widgets_note)))),
            )
        )
    }

    /** Every permission Weather can use: what it's for, whether it's on, and a tap to change it. */
    private fun permissions(): SettingsPage = SettingsPage(
        PERMISSIONS, s(R.string.w_permissions), org.fossify.commons.R.drawable.plenty_ic_key, s(R.string.w_permissions_desc), listOf(
            SettingsSection(
                null, Permissions.all(this).map { p ->
                    SettingsRow.Action(p.title, p.info, value = { if (p.granted(this)) s(R.string.w_perm_on) else s(R.string.w_perm_off) }, icon = p.icon) { a -> Permissions.change(a, p) }
                }
            ),
            SettingsSection(
                null, listOf(
                    SettingsRow.Action(s(R.string.w_perm_all), s(R.string.w_perm_all_info), icon = org.fossify.commons.R.drawable.plenty_ic_key) { a -> Permissions.openAppSettings(a) },
                    SettingsRow.Note(s(R.string.w_permissions_note)),
                )
            ),
        )
    )

    private fun connectSummary(): String {
        val client = org.plentysoftware.connect.Connect.client(this)
        if (!client.isJoined) return s(R.string.w_sync_off)
        val last = org.plentysoftware.connect.Connect.lastSync(this)
        return org.plentysoftware.connect.Connect.lastProblem(this)?.let { s(R.string.w_sync_problem) }
            ?: if (last > 0) s(R.string.w_sync_on_last, Words.ago(last).replaceFirstChar { it.lowercase() }) else s(R.string.w_sync_on)
    }

    private fun notify(): SettingsPage {
        val times = listOf(-1 to "Off") + listOf(360, 390, 420, 450, 480, 510, 540).map { it to String.format(java.util.Locale.getDefault(), "%d:%02d am", it / 60, it % 60) }
        return SettingsPage(
            NOTIFY, s(R.string.w_notification_settings), org.fossify.commons.R.drawable.plenty_ic_bell, s(R.string.w_notify_desc), listOf(
                SettingsSection(
                    s(R.string.w_section_warnings), listOf(
                        SettingsRow.Toggle(s(R.string.w_n_warnings), s(R.string.w_n_warnings_info), get = { prefs.notifyWarnings }, set = { prefs.notifyWarnings = it; AlertWorker.schedule(this, replace = true) }),
                        SettingsRow.Toggle(s(R.string.w_n_urgent), s(R.string.w_n_urgent_info), get = { prefs.urgentThroughDnd }, set = { prefs.urgentThroughDnd = it; Notify.channels(this) },
                            visible = { prefs.notifyWarnings }),
                        SettingsRow.Choice(s(R.string.w_n_places), null, options = { listOf("all" to "All my places", "first" to "Only my first place") },
                            get = { prefs.notifyPlaces }, set = { prefs.notifyPlaces = it }),
                        SettingsRow.Choice(s(R.string.w_n_every), s(R.string.w_n_every_info), options = { listOf(15 to "15 minutes", 30 to "30 minutes", 60 to "1 hour", 180 to "3 hours") },
                            get = { prefs.checkEvery }, set = { prefs.checkEvery = it; AlertWorker.schedule(this, replace = true) }),
                    )
                ),
                SettingsSection(
                    s(R.string.w_section_rain), listOf(
                        SettingsRow.Toggle(s(R.string.w_n_rain), s(R.string.w_n_rain_info), get = { prefs.notifyRain }, set = { prefs.notifyRain = it; AlertWorker.schedule(this, replace = true) }),
                        SettingsRow.Choice(s(R.string.w_n_daily), s(R.string.w_n_daily_info), options = { times }, get = { prefs.dailyAt }, set = { prefs.dailyAt = it; AlertWorker.schedule(this, replace = true) }),
                    )
                ),
                SettingsSection(
                    null, listOf(
                        SettingsRow.Action(s(R.string.w_android_notifications), s(R.string.w_android_notifications_info), icon = org.fossify.commons.R.drawable.plenty_ic_bell) { a ->
                            SharedPages.openNotificationSettings(a)
                        },
                    )
                ),
            )
        )
    }

    private fun about() = SettingsPage(
        ABOUT, s(R.string.w_about), org.fossify.commons.R.drawable.plenty_ic_about, s(R.string.w_about_desc), listOf(
            SettingsSection(
                null, listOf(
                    SettingsRow.Action(s(R.string.w_version), value = { BuildConfig.VERSION_NAME }) {},
                    SettingsRow.Action(s(R.string.w_licence), value = { "GPL-3.0" }) { open(it, "$REPO/blob/main/LICENSE") },
                    SettingsRow.Action(s(R.string.w_source_code), value = { REPO.removePrefix("https://") }) { open(it, REPO) },
                    SettingsRow.Action(s(R.string.w_privacy_policy)) { open(it, org.plentysoftware.welcome.PlentyWelcome.PRIVACY_URL) },
                )
            ),
            SettingsSection(s(R.string.w_section_thanks), listOf(SettingsRow.Note(s(R.string.w_credits)))),
            SettingsSection(null, listOf(SettingsRow.Note(s(R.string.w_privacy)))),
        )
    )

    private fun changed() = WeatherWidget.updateAll(this)

    /** A source changed: every place's weather is fetched again next time (what's kept still shows until then). */
    private fun refresh() {
        Places.all(this).forEach { WeatherRepo.markStale(this, it.id) }
        WeatherWidget.updateAll(this)
    }

    private fun edit(a: Activity, title: String, value: String, secret: Boolean, done: (String) -> Unit) {
        val field = EditText(a).apply {
            setText(value)
            inputType = InputType.TYPE_CLASS_TEXT or if (secret) InputType.TYPE_TEXT_VARIATION_PASSWORD else InputType.TYPE_TEXT_VARIATION_URI
            setSelection(text.length)
        }
        val holder = FrameLayout(a).apply { setPadding(PlentyUi.dp(a, 20), PlentyUi.dp(a, 8), PlentyUi.dp(a, 20), 0); addView(field) }
        AlertDialog.Builder(a).setTitle(title).setView(holder)
            .setPositiveButton(android.R.string.ok) { _, _ -> done(field.text.toString().trim()); screen.draw() }
            .setNegativeButton(android.R.string.cancel, null).showPlenty(a)
    }

    private fun open(activity: Activity, url: String) {
        try {
            activity.startActivity(Intent(Intent.ACTION_VIEW, Uri.parse(url)))
        } catch (_: Exception) {
        }
    }

    companion object {
        const val EXTRA_PAGE = "weather_page"
        const val SOURCES = "sources"
        const val UNITS = "units"
        const val TILES = "tiles"
        const val WIDGETS = "widgets"
        const val NOTIFY = "notify"
        const val ABOUT = "about"
        const val PERMISSIONS = "permissions"
        const val REPO = "https://github.com/plentysoftware/plenty-weather"
    }
}
