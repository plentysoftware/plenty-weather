package org.plentysoftware.weather

import android.app.PendingIntent
import android.appwidget.AppWidgetManager
import android.appwidget.AppWidgetProvider
import android.content.ComponentName
import android.content.Context
import android.content.Intent
import android.graphics.Bitmap
import android.graphics.Canvas
import android.widget.RemoteViews
import org.plentysoftware.theme.PlentyTheme

/** A home-screen widget: your first place, its temperature, the conditions and today's high and low. */
class WeatherWidget : AppWidgetProvider() {
    override fun onUpdate(context: Context, manager: AppWidgetManager, ids: IntArray) {
        ids.forEach { draw(context, manager, it) }
    }

    companion object {
        fun updateAll(c: Context) {
            val m = AppWidgetManager.getInstance(c) ?: return
            val ids = runCatching { m.getAppWidgetIds(ComponentName(c, WeatherWidget::class.java)) }.getOrNull() ?: return
            ids.forEach { draw(c, m, it) }
        }

        private fun draw(c: Context, m: AppWidgetManager, id: Int) {
            val v = RemoteViews(c.packageName, R.layout.weather_widget)
            val place = Places.all(c).firstOrNull()
            val w = place?.let { WeatherRepo.cached(c, it) }
            val u = Units.of(c)
            val bar = PlentyTheme.barColor(c)
            val on = PlentyTheme.onColor(bar)
            v.setInt(R.id.widget_root, "setBackgroundColor", bar)
            v.setTextColor(R.id.widget_temp, on)
            v.setTextColor(R.id.widget_place, on)
            v.setTextColor(R.id.widget_line, on)
            if (place == null || w == null) {
                v.setTextViewText(R.id.widget_temp, "–")
                v.setTextViewText(R.id.widget_place, c.getString(R.string.w_app_title))
                v.setTextViewText(R.id.widget_line, c.getString(R.string.w_widget_empty))
            } else {
                val d = w.days.firstOrNull()
                v.setTextViewText(R.id.widget_temp, u.temp(w.now?.tempC))
                v.setTextViewText(R.id.widget_place, place.name)
                v.setTextViewText(R.id.widget_line, listOfNotNull(Words.condition(w.now?.code ?: d?.code ?: Condition.UNKNOWN, w.now?.isNight ?: false),
                    d?.let { "${u.temp(it.minC)} / ${u.temp(it.maxC)}" }).joinToString(" · "))
                val bmp = Bitmap.createBitmap(144, 144, Bitmap.Config.ARGB_8888)
                ConditionIcon(w.now?.code ?: d?.code ?: Condition.UNKNOWN, w.now?.isNight ?: false, onDark = PlentyTheme.luminance(bar) < 0.45).apply {
                    setBounds(0, 0, 144, 144); draw(Canvas(bmp))
                }
                v.setImageViewBitmap(R.id.widget_icon, bmp)
            }
            val open = PendingIntent.getActivity(c, 0, Intent(c, MainActivity::class.java), PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT)
            v.setOnClickPendingIntent(R.id.widget_root, open)
            runCatching { m.updateAppWidget(id, v) }
        }
    }
}
