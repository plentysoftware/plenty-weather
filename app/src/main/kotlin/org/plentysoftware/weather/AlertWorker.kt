package org.plentysoftware.weather

import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.content.Context
import android.content.Intent
import android.os.Build
import androidx.core.app.NotificationCompat
import androidx.core.app.NotificationManagerCompat
import androidx.work.Constraints
import androidx.work.ExistingPeriodicWorkPolicy
import androidx.work.NetworkType
import androidx.work.PeriodicWorkRequestBuilder
import androidx.work.WorkManager
import androidx.work.Worker
import androidx.work.WorkerParameters
import java.util.Calendar
import java.util.concurrent.TimeUnit

/**
 * Checks in the background (every 30 minutes by default, only with a network) for new BOM warnings for your places,
 * rain about to start, and once a day the morning forecast. It only asks BOM and Open-Meteo about the places you
 * saved; "My location" uses where the phone last was while the app was open (no background location).
 */
class AlertWorker(context: Context, params: WorkerParameters) : Worker(context, params) {
    override fun doWork(): Result {
        val c = applicationContext
        val prefs = WeatherPrefs(c)
        val places = Places.all(c).let { if (prefs.notifyPlaces == "first") it.take(1) else it }
        if (places.isEmpty()) return Result.success()
        val seen = c.getSharedPreferences("plenty_weather_seen", Context.MODE_PRIVATE)
        val now = System.currentTimeMillis()
        places.forEachIndexed { index, place ->
            val (p, w) = try {
                WeatherRepo.fetch(c, place)
            } catch (_: Exception) {
                return@forEachIndexed
            }
            if (p != place) Places.update(c, p)
            if (prefs.notifyWarnings) {
                w.warnings.forEach { wr ->
                    // a warning is told about once per issue (a renewal with new words is told again)
                    val key = "${p.id}|${wr.id}|${wr.issued ?: 0}"
                    if (!seen.contains(key)) {
                        seen.edit().putLong(key, now).apply()
                        Notify.warning(c, p, wr)
                    }
                }
            }
            if (prefs.notifyRain) {
                val soon = w.nextHour.firstOrNull { it.at > now && it.at < now + 45 * 60_000 && it.rainMm >= 0.2 }
                val rainingNow = w.nextHour.any { it.at in (now - 15 * 60_000)..now && it.rainMm >= 0.2 }
                val key = "rain|${p.id}"
                // once per wet spell: not again until it's been dry for 3 hours
                val last = seen.getLong(key, 0)
                if (soon != null && !rainingNow && now - last > 3 * 3600_000L) {
                    seen.edit().putLong(key, now).apply()
                    Notify.rain(c, p, soon.at)
                } else if (rainingNow) seen.edit().putLong(key, now).apply()
            }
            if (index == 0 && prefs.dailyAt >= 0) {
                val cal = Calendar.getInstance()
                val minutes = cal.get(Calendar.HOUR_OF_DAY) * 60 + cal.get(Calendar.MINUTE)
                val day = "daily|${cal.get(Calendar.YEAR)}-${cal.get(Calendar.DAY_OF_YEAR)}"
                if (minutes >= prefs.dailyAt && minutes < prefs.dailyAt + 180 && !seen.contains(day)) {
                    seen.edit().putLong(day, now).apply()
                    w.days.firstOrNull()?.let { Notify.daily(c, p, it) }
                }
            }
        }
        // forget what was told more than 10 days ago
        seen.all.filter { (it.value as? Long ?: 0) < now - 10 * 86_400_000L }.keys.forEach { seen.edit().remove(it).apply() }
        WeatherWidget.updateAll(c)
        // the widgets show what was just fetched
        WeatherWidget.updateAll(c)
        return Result.success()
    }

    companion object {
        private const val NAME = "plenty_weather_alerts"

        fun schedule(c: Context, replace: Boolean = false) {
            val prefs = WeatherPrefs(c)
            val wm = WorkManager.getInstance(c)
            if (!prefs.notifyWarnings && !prefs.notifyRain && prefs.dailyAt < 0) {
                wm.cancelUniqueWork(NAME)
                return
            }
            Notify.channels(c)
            val every = prefs.checkEvery.coerceAtLeast(15).toLong()
            val req = PeriodicWorkRequestBuilder<AlertWorker>(every, TimeUnit.MINUTES)
                .setConstraints(Constraints.Builder().setRequiredNetworkType(NetworkType.CONNECTED).build())
                .build()
            wm.enqueueUniquePeriodicWork(NAME, if (replace) ExistingPeriodicWorkPolicy.UPDATE else ExistingPeriodicWorkPolicy.KEEP, req)
        }
    }
}

/** Weather's notifications: three channels people can tune in Android's settings. */
object Notify {
    const val URGENT = "weather_urgent"
    const val WARNINGS = "weather_warnings"
    const val RAIN = "weather_rain"
    const val DAILY = "weather_daily"

    fun channels(c: Context) {
        if (Build.VERSION.SDK_INT < 26) return
        val nm = c.getSystemService(NotificationManager::class.java) ?: return
        nm.createNotificationChannel(NotificationChannel(URGENT, "Emergency warnings", NotificationManager.IMPORTANCE_HIGH).apply {
            description = "Cyclones and the most serious storms and floods for your places. Can get through Do Not Disturb."
            setBypassDnd(WeatherPrefs(c).urgentThroughDnd)
            enableVibration(true)
        })
        nm.createNotificationChannel(NotificationChannel(WARNINGS, "Weather warnings", NotificationManager.IMPORTANCE_HIGH).apply {
            description = "BOM warnings for your places: storms, floods, fire weather, wind, heat."
        })
        nm.createNotificationChannel(NotificationChannel(RAIN, "Rain starting soon", NotificationManager.IMPORTANCE_DEFAULT).apply {
            description = "When rain is about to start where you are."
        })
        nm.createNotificationChannel(NotificationChannel(DAILY, "Daily forecast", NotificationManager.IMPORTANCE_LOW).apply {
            description = "The day's forecast each morning."
        })
    }

    private fun open(c: Context, place: Place, tab: String): PendingIntent {
        val i = Intent(c, MainActivity::class.java)
            .putExtra(MainActivity.EXTRA_TAB, tab).putExtra(MainActivity.EXTRA_PLACE, place.id)
            .addFlags(Intent.FLAG_ACTIVITY_NEW_TASK or Intent.FLAG_ACTIVITY_CLEAR_TOP)
        return PendingIntent.getActivity(c, (place.id + tab).hashCode(), i, PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT)
    }

    private fun post(c: Context, id: Int, n: NotificationCompat.Builder) {
        try {
            NotificationManagerCompat.from(c).notify(id, n.build())
        } catch (_: SecurityException) {
            // notifications aren't allowed: nothing to do
        }
    }

    fun warning(c: Context, place: Place, w: Warning) {
        val urgent = w.kind == "cyclone" || w.kind == "tsunami" || (w.level == "major" && w.kind in setOf("storm", "flood", "fire"))
        post(c, (place.id + w.id).hashCode(), NotificationCompat.Builder(c, if (urgent) URGENT else WARNINGS)
            .setSmallIcon(R.drawable.w_ic_alerts)
            .setContentTitle(w.short)
            .setContentText("${place.name}: ${w.title}")
            .setStyle(NotificationCompat.BigTextStyle().bigText("${place.name}: ${w.title}"))
            .setCategory(if (urgent) NotificationCompat.CATEGORY_ALARM else NotificationCompat.CATEGORY_STATUS)
            .setPriority(if (urgent) NotificationCompat.PRIORITY_MAX else NotificationCompat.PRIORITY_HIGH)
            .setContentIntent(open(c, place, MainActivity.ALERTS))
            .setAutoCancel(true))
    }

    fun rain(c: Context, place: Place, at: Long) {
        post(c, ("rain" + place.id).hashCode(), NotificationCompat.Builder(c, RAIN)
            .setSmallIcon(R.drawable.w_ic_today)
            .setContentTitle("Rain soon at ${place.name}")
            .setContentText("Rain is expected from about ${Words.time(c, at)}.")
            .setContentIntent(open(c, place, MainActivity.TODAY))
            .setAutoCancel(true))
    }

    fun daily(c: Context, place: Place, d: Day) {
        val u = Units.of(c)
        val words = listOfNotNull(d.short ?: Words.condition(d.code), "${u.temp(d.minC)} to ${u.temp(d.maxC)}", d.rainChance?.takeIf { it >= 10 }?.let { "$it% chance of rain" })
        post(c, ("daily" + place.id).hashCode(), NotificationCompat.Builder(c, DAILY)
            .setSmallIcon(R.drawable.w_ic_today)
            .setContentTitle("Today at ${place.name}")
            .setContentText(words.joinToString(" · "))
            .setStyle(NotificationCompat.BigTextStyle().bigText(d.text ?: words.joinToString(" · ")))
            .setContentIntent(open(c, place, MainActivity.TODAY))
            .setAutoCancel(true))
    }
}
