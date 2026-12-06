package org.plentysoftware.weather

import android.app.Activity
import android.appwidget.AppWidgetManager
import android.content.Intent
import android.os.Bundle
import org.plentysoftware.settings.PlentySettingsScreen
import org.plentysoftware.settings.SettingsPage
import org.plentysoftware.settings.SettingsRow
import org.plentysoftware.settings.SettingsSection

/**
 * Setting up one widget (0.2.0): opens when a widget is added, and from Settings › Make it yours › Widgets. Every change
 * shows on the widget straight away; there's nothing to save. Going back keeps the widget as it is.
 */
class WidgetSetupActivity : WeatherBaseActivity() {
    private lateinit var screen: PlentySettingsScreen
    private var widgetId = AppWidgetManager.INVALID_APPWIDGET_ID

    override fun onCreate(savedInstanceState: Bundle?) {
        widgetId = intent.getIntExtra(AppWidgetManager.EXTRA_APPWIDGET_ID, AppWidgetManager.INVALID_APPWIDGET_ID)
        // the widget is kept whatever happens here (going back keeps the choices so far)
        setResult(Activity.RESULT_OK, Intent().putExtra(AppWidgetManager.EXTRA_APPWIDGET_ID, widgetId))
        super.onCreate(savedInstanceState)
        if (widgetId == AppWidgetManager.INVALID_APPWIDGET_ID) {
            finish()
            return
        }
        screen = PlentySettingsScreen(this, ::page) { _ -> changed() }
        screen.onCreate()
    }

    override fun onResume() {
        super.onResume()
        if (::screen.isInitialized) screen.onResume()
    }

    private fun s(id: Int) = getString(id)

    private fun changed() {
        WeatherWidget.updateAll(this)
        WidgetWorker.schedule(this)
        WidgetWorker.refreshIfStale(this)
    }

    private fun save(place: String = WidgetPrefs.place(this, widgetId), style: String = WidgetPrefs.style(this, widgetId), bg: String = WidgetPrefs.background(this, widgetId), updated: Boolean = WidgetPrefs.showUpdated(this, widgetId)) {
        WidgetPrefs.set(this, widgetId, place, style, bg, updated)
        changed()
    }

    /** One page: this widget's choices. */
    @Suppress("UNUSED_PARAMETER")
    private fun page(id: String): SettingsPage = SettingsPage(
        PlentySettingsScreen.MAIN, s(R.string.w_widget_setup), R.drawable.w_ic_widget, s(R.string.w_widget_setup_desc),
        listOf(
            SettingsSection(
                null, listOf(
                    SettingsRow.Choice(
                        s(R.string.w_widget_place), s(R.string.w_widget_place_info),
                        options = {
                            listOf(WidgetPrefs.FIRST to s(R.string.w_widget_first_place)) +
                                (if (Places.all(this).any { it.mine }) listOf(WidgetPrefs.MINE to s(R.string.w_my_location)) else emptyList()) +
                                Places.all(this).filter { !it.mine }.map { it.id to it.name }
                        },
                        get = { WidgetPrefs.place(this, widgetId) }, set = { save(place = it) },
                    ),
                    SettingsRow.Choice(
                        s(R.string.w_widget_style), null,
                        options = { listOf(WidgetPrefs.COMPACT to s(R.string.w_widget_compact), WidgetPrefs.FORECAST to s(R.string.w_widget_forecast)) },
                        get = { WidgetPrefs.style(this, widgetId) }, set = { save(style = it) },
                    ),
                    SettingsRow.Choice(
                        s(R.string.w_widget_background), s(R.string.w_widget_background_info),
                        options = { listOf(WidgetPrefs.APP to s(R.string.w_widget_bg_app), WidgetPrefs.DARK to s(R.string.w_widget_bg_dark), WidgetPrefs.LIGHT to s(R.string.w_widget_bg_light), WidgetPrefs.CLEAR to s(R.string.w_widget_bg_clear)) },
                        get = { WidgetPrefs.background(this, widgetId) }, set = { save(bg = it) },
                    ),
                    SettingsRow.Toggle(s(R.string.w_widget_updated), s(R.string.w_widget_updated_info), get = { WidgetPrefs.showUpdated(this, widgetId) }, set = { save(updated = it) }),
                ),
            ),
            SettingsSection(
                null, listOf(
                    SettingsRow.Action(s(R.string.w_done), icon = R.drawable.w_ic_widget) { a -> a.finish() },
                ),
            ),
        ),
    )
}
