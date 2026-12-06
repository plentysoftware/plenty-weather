package org.plentysoftware.weather

import android.app.Activity
import android.content.Intent
import android.os.Bundle
import android.text.InputType
import android.view.inputmethod.EditorInfo
import android.widget.EditText
import android.widget.FrameLayout
import org.fossify.commons.extensions.getProperTextColor
import org.fossify.commons.extensions.toast
import org.plentysoftware.settings.ConnectPage
import org.plentysoftware.settings.PlentyPermissions
import org.plentysoftware.settings.PlentySettingsScreen
import org.plentysoftware.settings.SettingsPage
import org.plentysoftware.settings.SettingsRow
import org.plentysoftware.settings.SettingsSection
import org.plentysoftware.settings.SharedPages
import org.plentysoftware.ui.PlentyAlertBuilder
import org.plentysoftware.ui.PlentyUi

/**
 * Weather's settings: the same pages, names and order as every Plenty app (Plenty Connect first, then Your data,
 * then Weather's own, Notifications, Permissions, the look, Privacy and security, Help). Widgets are under Make it
 * yours, the warning and rain notifications under Notifications.
 */
class WeatherSettingsActivity : WeatherBaseActivity() {
    private lateinit var screen: PlentySettingsScreen
    private val prefs by lazy { WeatherPrefs(this) }

    override fun onCreate(savedInstanceState: Bundle?) {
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
        ConnectPage.ID -> ConnectPage.page(
            activity = this,
            kinds = listOf(WeatherSync.KIND_PLACES to s(R.string.w_sync_places), WeatherSync.KIND_SETTINGS to s(R.string.w_sync_settings)),
            // the page runs Weather's registered sync itself and shows how it went; this is only its fallback
            syncNow = { WeatherSync.maybeSync(this, force = true) { runOnUiThread { if (!isDestroyed) screen.draw() } } },
            redraw = { screen.draw() },
            note = s(R.string.w_connect_note),
        )
        SharedPages.YOUR_DATA -> SharedPages.yourData(this, note = s(R.string.w_your_data_note))
        SharedPages.PRIVACY -> SharedPages.privacy(this, { screen.draw() }, more = listOf(
            SettingsSection(
                s(R.string.w_section_other_apps), listOf(
                    SettingsRow.Toggle(s(R.string.w_share_today), s(R.string.w_share_today_info), get = { prefs.shareToday }, set = { prefs.shareToday = it }),
                )
            ),
        ))
        else -> SharedPages.shared(this, id) { screen.draw() }
    }

    private fun main(): SettingsPage {
        SharedPages.issuesUrl = "$REPO/issues"
        // widgets live under Make it yours, like every Plenty app's
        SharedPages.makeItYoursExtras = { c ->
            listOf(SettingsSection(c.getString(R.string.w_widgets), listOf(SettingsRow.Page(c.getString(R.string.w_widgets), R.drawable.w_ic_widget, WIDGETS))))
        }
        return SharedPages.main(
            context = this,
            icon = R.drawable.w_ic_today,
            description = s(R.string.w_settings_desc),
            appSections = listOf(
                SettingsSection(
                    s(R.string.w_section_weather), listOf(
                        SettingsRow.Action(s(R.string.w_places), icon = R.drawable.w_ic_place) { a -> a.startActivity(Intent(a, PlacesActivity::class.java)) },
                        SettingsRow.Page(s(R.string.w_sources), R.drawable.w_ic_sources, SOURCES),
                        SettingsRow.Page(s(R.string.w_units), R.drawable.w_ic_units, UNITS),
                        SettingsRow.Page(s(R.string.w_today_screen), R.drawable.w_ic_tiles, TILES),
                    )
                ),
            ),
            notificationsPage = NOTIFY,
            permissions = permissionList(),
            extraHelp = listOf(
                SettingsRow.Action(s(R.string.w_connection_check), icon = R.drawable.w_ic_sources) { a -> ConnectionCheck.show(a, Places.all(a).getOrNull(prefs.selected)) },
            ),
            helpUrl = "$REPO#help",
            about = SharedPages.AboutInfo(
                sourceUrl = REPO,
                credits = listOf(
                    s(R.string.w_credit_bom) to "https://www.bom.gov.au",
                    s(R.string.w_credit_open_meteo) to "https://open-meteo.com",
                    s(R.string.w_credit_osm) to "https://www.openstreetmap.org/copyright",
                    s(R.string.w_credit_socket) to "https://github.com/chris-horner/SocketWeather",
                    s(R.string.w_credit_okhttp) to "https://square.github.io/okhttp/",
                ),
                extra = listOf(
                    SettingsRow.Action(s(R.string.w_privacy_policy)) { a -> SharedPages.openLink(a, org.plentysoftware.welcome.PlentyWelcome.PRIVACY_URL) },
                ),
            ),
        )
    }

    /**
     * The Permissions page: what Weather's manifest asks for (location, notifications), in Weather's words, then the
     * two Android keeps on its own pages (through Do Not Disturb, unrestricted battery), then the internet, which every
     * app has and can't be turned off.
     */
    private fun permissionList(): List<PlentyPermissions.Need> {
        PlentyPermissions.why = mapOf(
            PlentyPermissions.LOCATION to s(R.string.w_perm_location_info),
            PlentyPermissions.NOTIFICATIONS to s(R.string.w_perm_notifications_info),
            PlentyPermissions.BATTERY to s(R.string.w_perm_battery_info),
        )
        return PlentyPermissions.declared(this) + listOf(
            PlentyPermissions.Need(
                "dnd", s(R.string.w_perm_dnd), s(R.string.w_perm_dnd_info),
                { c -> (c.getSystemService(android.content.Context.NOTIFICATION_SERVICE) as? android.app.NotificationManager)?.isNotificationPolicyAccessGranted == true },
            ) { a -> openOr(a, Intent(android.provider.Settings.ACTION_NOTIFICATION_POLICY_ACCESS_SETTINGS)) },
            PlentyPermissions.battery(this),
            PlentyPermissions.Need("internet", s(R.string.w_perm_internet), s(R.string.w_perm_internet_info), { true }) { a ->
                org.plentysoftware.ui.PlentyDialogs.show(a, s(R.string.w_perm_internet), s(R.string.w_perm_internet_info), s(R.string.w_ok), {})
            },
        )
    }

    private fun openOr(a: Activity, intent: Intent) {
        try {
            a.startActivity(intent)
        } catch (_: Exception) {
            SharedPages.openAppDetails(a)
        }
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

    /**
     * Weather units: wind and pressure, which have more choices than metric or imperial. Each follows Format until
     * changed. Temperature, rain and visibility are Format's own (a row here goes there).
     */
    private fun units(): SettingsPage {
        val metric = org.plentysoftware.theme.PlentyRegion.metric(this)
        fun follow(shown: String) = getString(R.string.w_follow_format, shown)
        return SettingsPage(
            UNITS, s(R.string.w_units), R.drawable.w_ic_units, s(R.string.w_units_desc), listOf(
                SettingsSection(
                    null, listOf(
                        SettingsRow.Choice(s(R.string.w_unit_wind), null, options = {
                            listOf(Units.DEFAULT to follow(if (metric) "km/h" else "mph"), Units.KMH to "km/h", Units.MS to "m/s", Units.KN to "Knots", Units.MPH to "mph", Units.BFT to "Beaufort")
                        }, get = { prefs.unitWind }, set = { prefs.unitWind = it; changed() }),
                        SettingsRow.Choice(s(R.string.w_unit_pressure), null, options = {
                            listOf(Units.DEFAULT to follow(if (metric) "hPa" else "inHg"), Units.HPA to "hPa", Units.INHG to "inHg", Units.MMHG to "mmHg")
                        }, get = { prefs.unitPressure }, set = { prefs.unitPressure = it; changed() }),
                    )
                ),
                SettingsSection(
                    s(R.string.w_section_from_format), listOf(
                        SettingsRow.Note(s(R.string.w_units_note)),
                        SettingsRow.Page(s(R.string.w_open_format), org.fossify.commons.R.drawable.plenty_ic_globe, SharedPages.FORMAT),
                    )
                ),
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

    private fun notify(): SettingsPage {
        val times = listOf(-1 to s(R.string.w_off)) + listOf(360, 390, 420, 450, 480, 510, 540).map { it to Words.clock(this, it) }
        // the shared Notifications page: Weather's warnings and rain first, Android's notification settings last
        return SharedPages.notifications(
            this, NOTIFY, s(R.string.w_notify_desc), listOf(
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
            ),
        )
    }

    private fun changed() = WeatherWidget.updateAll(this)

    /** A source changed: every place's weather is fetched again next time (what's kept still shows until then). */
    private fun refresh() {
        Places.all(this).forEach { WeatherRepo.markStale(this, it.id) }
        WeatherWidget.updateAll(this)
    }

    /** A line of text for a setting (the key hidden as it's typed, the address as a web address). */
    private fun edit(a: Activity, title: String, value: String, secret: Boolean, done: (String) -> Unit) {
        lateinit var dialog: androidx.appcompat.app.AlertDialog
        val field = EditText(a).apply {
            setText(value)
            inputType = InputType.TYPE_CLASS_TEXT or if (secret) InputType.TYPE_TEXT_VARIATION_PASSWORD else InputType.TYPE_TEXT_VARIATION_URI
            isSingleLine = true
            imeOptions = EditorInfo.IME_ACTION_DONE
            hint = title
            contentDescription = title
            minHeight = PlentyUi.dp(a, 52)
            setTextColor(a.getProperTextColor())
            PlentyUi.readableHint(this)
            setSelection(text.length)
            setOnEditorActionListener { _, action, _ ->
                if (action == EditorInfo.IME_ACTION_DONE) {
                    done(text.toString().trim()); screen.draw(); dialog.dismiss(); true
                } else false
            }
        }
        val holder = FrameLayout(a).apply { setPadding(PlentyUi.dp(a, 24), PlentyUi.dp(a, 8), PlentyUi.dp(a, 24), 0); addView(field) }
        dialog = PlentyAlertBuilder(a).setTitle(title).setView(holder)
            .setPositiveButton(android.R.string.ok) { _, _ -> done(field.text.toString().trim()); screen.draw() }
            .setNegativeButton(android.R.string.cancel, null).show()
    }

    companion object {
        const val SOURCES = "sources"
        const val UNITS = "units"
        const val TILES = "tiles"
        const val WIDGETS = "widgets"
        const val NOTIFY = "notify"
        const val REPO = "https://github.com/plentysoftware/plenty-weather"
    }
}
