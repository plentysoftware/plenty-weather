package org.plentysoftware.weather

import android.app.PendingIntent
import android.appwidget.AppWidgetManager
import android.appwidget.AppWidgetProvider
import android.content.ComponentName
import android.content.Context
import android.content.Intent
import android.graphics.Bitmap
import android.graphics.Canvas
import android.graphics.Color
import android.view.View
import android.widget.RemoteViews
import androidx.work.Constraints
import androidx.work.ExistingPeriodicWorkPolicy
import androidx.work.ExistingWorkPolicy
import androidx.work.NetworkType
import androidx.work.OneTimeWorkRequestBuilder
import androidx.work.PeriodicWorkRequestBuilder
import androidx.work.WorkManager
import androidx.work.Worker
import androidx.work.WorkerParameters
import org.plentysoftware.theme.PlentyTheme
import java.util.TimeZone
import java.util.concurrent.TimeUnit

/**
 * Home-screen widgets (0.2.0): each one shows the place picked for it (your first place, My location, or any of
 * your places), compact or with the next days, on the app colour, dark, light or see-through. They keep themselves
 * up to date in the background ([WidgetWorker]), not only when the app is opened.
 */
class WeatherWidget : AppWidgetProvider() {
    override fun onUpdate(context: Context, manager: AppWidgetManager, ids: IntArray) {
        ids.forEach { draw(context, manager, it) }
        WidgetWorker.schedule(context)
        WidgetWorker.refreshIfStale(context)
    }

    override fun onDeleted(context: Context, ids: IntArray) {
        ids.forEach { WidgetPrefs.forget(context, it) }
    }

    override fun onDisabled(context: Context) {
        WidgetWorker.schedule(context)
    }

    override fun onAppWidgetOptionsChanged(context: Context, manager: AppWidgetManager, id: Int, newOptions: android.os.Bundle) {
        draw(context, manager, id)
    }

    companion object {
        fun ids(c: Context): List<Int> {
            val m = AppWidgetManager.getInstance(c) ?: return emptyList()
            return runCatching { m.getAppWidgetIds(ComponentName(c, WeatherWidget::class.java)) }.getOrNull()?.toList().orEmpty()
        }

        fun updateAll(c: Context) {
            val m = AppWidgetManager.getInstance(c) ?: return
            ids(c).forEach { draw(c, m, it) }
        }

        /** The place a widget shows (its own pick, else the first place). */
        fun placeFor(c: Context, id: Int): Place? {
            val all = Places.all(c)
            return when (val pick = WidgetPrefs.place(c, id)) {
                WidgetPrefs.FIRST -> all.firstOrNull()
                WidgetPrefs.MINE -> all.firstOrNull { it.mine } ?: all.firstOrNull()
                else -> all.firstOrNull { it.id == pick } ?: all.firstOrNull()
            }
        }

        fun draw(c: Context, m: AppWidgetManager, id: Int) {
            val style = WidgetPrefs.style(c, id)
            val v = RemoteViews(c.packageName, if (style == WidgetPrefs.FORECAST) R.layout.weather_widget_forecast else R.layout.weather_widget)
            val place = placeFor(c, id)
            val w = place?.let { WeatherRepo.cached(c, it) }?.takeIf { !it.isEmpty }
            val u = Units.of(c)
            val (bg, on) = colours(c, WidgetPrefs.background(c, id))
            v.setInt(R.id.widget_root, "setBackgroundColor", bg)
            listOf(R.id.widget_temp, R.id.widget_place, R.id.widget_line).forEach { v.setTextColor(it, on) }
            if (place == null || w == null) {
                v.setTextViewText(R.id.widget_temp, "–")
                v.setTextViewText(R.id.widget_place, place?.name ?: c.getString(R.string.w_app_title))
                v.setTextViewText(R.id.widget_line, c.getString(if (place == null) R.string.w_widget_empty else R.string.w_widget_waiting))
                v.setImageViewBitmap(R.id.widget_icon, icon(Condition.UNKNOWN, false, on))
                if (style == WidgetPrefs.FORECAST) v.setViewVisibility(R.id.widget_days, View.GONE)
            } else {
                val zone = place.timezone?.let { TimeZone.getTimeZone(it) } ?: TimeZone.getDefault()
                val d = w.days.firstOrNull()
                v.setTextViewText(R.id.widget_temp, u.temp(w.now?.tempC ?: d?.maxC))
                v.setTextViewText(R.id.widget_place, place.name)
                val parts = listOfNotNull(
                    Words.condition(w.now?.code ?: d?.code ?: Condition.UNKNOWN, w.now?.isNight ?: false),
                    d?.let { "${u.temp(it.minC)} / ${u.temp(it.maxC)}" },
                    if (WidgetPrefs.showUpdated(c, id)) Words.ago(w.fetchedAt) else null,
                )
                v.setTextViewText(R.id.widget_line, parts.joinToString(" · "))
                v.setImageViewBitmap(R.id.widget_icon, icon(w.now?.code ?: d?.code ?: Condition.UNKNOWN, w.now?.isNight ?: false, on))
                if (style == WidgetPrefs.FORECAST) {
                    v.setViewVisibility(R.id.widget_days, View.VISIBLE)
                    val cells = listOf(
                        Triple(R.id.widget_d1, R.id.widget_d1_icon, R.id.widget_d1_temp), Triple(R.id.widget_d2, R.id.widget_d2_icon, R.id.widget_d2_temp),
                        Triple(R.id.widget_d3, R.id.widget_d3_icon, R.id.widget_d3_temp), Triple(R.id.widget_d4, R.id.widget_d4_icon, R.id.widget_d4_temp),
                        Triple(R.id.widget_d5, R.id.widget_d5_icon, R.id.widget_d5_temp),
                    )
                    cells.forEachIndexed { i, (name, img, temp) ->
                        val day = w.days.getOrNull(i + 1)
                        v.setTextColor(name, on)
                        v.setTextColor(temp, on)
                        v.setTextViewText(name, day?.let { Words.weekday(it.date, zone) } ?: "")
                        v.setTextViewText(temp, day?.let { "${u.tempNumber(it.maxC)}°/${u.tempNumber(it.minC)}°" } ?: "")
                        v.setImageViewBitmap(img, icon(day?.code ?: Condition.UNKNOWN, false, on, 96))
                    }
                }
            }
            val open = PendingIntent.getActivity(
                c, id,
                Intent(c, MainActivity::class.java).putExtra(MainActivity.EXTRA_PLACE, place?.id).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK),
                PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT,
            )
            v.setOnClickPendingIntent(R.id.widget_root, open)
            runCatching { m.updateAppWidget(id, v) }
        }

        private fun icon(code: Condition, night: Boolean, on: Int, size: Int = 144): Bitmap {
            val bmp = Bitmap.createBitmap(size, size, Bitmap.Config.ARGB_8888)
            ConditionIcon(code, night, onDark = PlentyTheme.luminance(on) > 0.5).apply { setBounds(0, 0, size, size); draw(Canvas(bmp)) }
            return bmp
        }

        /** The widget's background and the text colour on it. */
        fun colours(c: Context, background: String): Pair<Int, Int> = when (background) {
            WidgetPrefs.DARK -> 0xF0161A1F.toInt() to Color.WHITE
            WidgetPrefs.LIGHT -> 0xF5FFFFFF.toInt() to 0xFF161A1F.toInt()
            WidgetPrefs.CLEAR -> 0x55000000 to Color.WHITE
            else -> PlentyTheme.barColor(c).let { it to PlentyTheme.onColor(it) }
        }
    }
}

/** Each widget's own choices, kept by its id. */
object WidgetPrefs {
    const val FIRST = "first"
    const val MINE = "mine"
    const val COMPACT = "compact"
    const val FORECAST = "forecast"
    const val APP = "app"
    const val DARK = "dark"
    const val LIGHT = "light"
    const val CLEAR = "clear"

    private fun p(c: Context) = c.getSharedPreferences("plenty_weather_widgets", Context.MODE_PRIVATE)
    fun place(c: Context, id: Int): String = p(c).getString("place_$id", FIRST) ?: FIRST
    fun style(c: Context, id: Int): String = p(c).getString("style_$id", COMPACT) ?: COMPACT
    fun background(c: Context, id: Int): String = p(c).getString("bg_$id", APP) ?: APP
    fun showUpdated(c: Context, id: Int) = p(c).getBoolean("updated_$id", false)
    fun set(c: Context, id: Int, place: String, style: String, background: String, updated: Boolean) =
        p(c).edit().putString("place_$id", place).putString("style_$id", style).putString("bg_$id", background).putBoolean("updated_$id", updated).apply()
    fun forget(c: Context, id: Int) = p(c).edit().remove("place_$id").remove("style_$id").remove("bg_$id").remove("updated_$id").apply()

    /**
     * How often widgets fetch new weather by themselves, in minutes (0: only when the app is opened). Kept with
     * Weather's settings since 0.20.0 (so it goes to a new phone); this file keeps only each widget's own choices.
     */
    fun every(c: Context): Int {
        val old = p(c)
        if (old.contains("every")) {
            WeatherPrefs(c).widgetEvery = old.getInt("every", 60)
            old.edit().remove("every").apply()
        }
        return WeatherPrefs(c).widgetEvery.takeIf { it == 0 || it >= 15 } ?: 60
    }

    fun setEvery(c: Context, minutes: Int) {
        WeatherPrefs(c).widgetEvery = minutes
    }
}

/** Keeps the widgets' places up to date in the background, at the interval picked in Settings › Make it yours › Widgets. */
class WidgetWorker(context: Context, params: WorkerParameters) : Worker(context, params) {
    override fun doWork(): Result {
        val c = applicationContext
        val ids = WeatherWidget.ids(c)
        if (ids.isEmpty()) return Result.success()
        ids.mapNotNull { WeatherWidget.placeFor(c, it) }.distinctBy { it.id }.forEach { place ->
            if (System.currentTimeMillis() - WeatherRepo.fetchedAt(c, place) < 10 * 60_000) return@forEach
            runCatching { WeatherRepo.fetch(c, place) }.getOrNull()?.let { (p, _) -> if (p != place) Places.update(c, p) }
        }
        WeatherWidget.updateAll(c)
        return Result.success()
    }

    companion object {
        private const val NAME = "weather-widgets"
        private const val NOW = "weather-widgets-now"

        fun schedule(c: Context) {
            val wm = runCatching { WorkManager.getInstance(c) }.getOrNull() ?: return
            val every = WidgetPrefs.every(c)
            if (WeatherWidget.ids(c).isEmpty() || every <= 0) {
                wm.cancelUniqueWork(NAME)
                return
            }
            val req = PeriodicWorkRequestBuilder<WidgetWorker>(every.coerceAtLeast(15).toLong(), TimeUnit.MINUTES)
                .setConstraints(Constraints.Builder().setRequiredNetworkType(NetworkType.CONNECTED).build())
                .build()
            wm.enqueueUniquePeriodicWork(NAME, ExistingPeriodicWorkPolicy.UPDATE, req)
        }

        /** Fetch now (a widget was just added or changed, or Update now). */
        fun now(c: Context) {
            val wm = runCatching { WorkManager.getInstance(c) }.getOrNull() ?: return
            wm.enqueueUniqueWork(NOW, ExistingWorkPolicy.REPLACE, OneTimeWorkRequestBuilder<WidgetWorker>()
                .setConstraints(Constraints.Builder().setRequiredNetworkType(NetworkType.CONNECTED).build()).build())
        }

        /** A widget showing weather older than its interval gets new weather now. */
        fun refreshIfStale(c: Context) {
            val every = WidgetPrefs.every(c).takeIf { it > 0 } ?: return
            val stale = WeatherWidget.ids(c).mapNotNull { WeatherWidget.placeFor(c, it) }.any {
                System.currentTimeMillis() - WeatherRepo.fetchedAt(c, it) > every * 60_000L
            }
            if (stale) now(c)
        }
    }
}
