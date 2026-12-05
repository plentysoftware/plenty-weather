package org.plentysoftware.weather

import android.Manifest
import android.app.Activity
import android.app.NotificationManager
import android.content.Context
import android.content.Intent
import android.content.pm.PackageManager
import android.net.Uri
import android.os.Build
import android.os.PowerManager
import android.provider.Settings
import androidx.core.app.NotificationManagerCompat
import androidx.core.content.ContextCompat
import org.plentysoftware.ui.PlentyDialogs

/**
 * Settings › Permissions (0.2.0): every permission Weather can use, what it's for, whether it's on, and a tap to
 * turn it on or off. Android only lets an app ask for a permission, not take one away, so turning one off opens
 * Android's own page for Weather, with a line saying where to tap.
 */
object Permissions {
    class Perm(
        val id: String,
        val title: String,
        val info: String,
        val icon: Int,
        val granted: (Context) -> Boolean,
        /** What to ask Android for to turn it on (null: it's switched on in Android's settings). */
        val request: Array<String>?,
        /** Android's page for it (on and off). */
        val settings: (Context) -> Intent,
    )

    const val REQUEST = 41

    fun all(c: Context): List<Perm> = listOfNotNull(
        Perm(
            "location", c.getString(R.string.w_perm_location), c.getString(R.string.w_perm_location_info), R.drawable.w_ic_my_location,
            { Here.allowed(it) }, arrayOf(Manifest.permission.ACCESS_COARSE_LOCATION), { appDetails(it) },
        ),
        Perm(
            "notifications", c.getString(R.string.w_perm_notifications), c.getString(R.string.w_perm_notifications_info), org.fossify.commons.R.drawable.plenty_ic_bell,
            { NotificationManagerCompat.from(it).areNotificationsEnabled() },
            if (Build.VERSION.SDK_INT >= 33) arrayOf(Manifest.permission.POST_NOTIFICATIONS) else null,
            { notificationSettings(it) },
        ),
        Perm(
            "dnd", c.getString(R.string.w_perm_dnd), c.getString(R.string.w_perm_dnd_info), org.fossify.commons.R.drawable.plenty_ic_bell,
            { (it.getSystemService(Context.NOTIFICATION_SERVICE) as? NotificationManager)?.isNotificationPolicyAccessGranted == true },
            null, { Intent(Settings.ACTION_NOTIFICATION_POLICY_ACCESS_SETTINGS) },
        ),
        Perm(
            "battery", c.getString(R.string.w_perm_battery), c.getString(R.string.w_perm_battery_info), org.fossify.commons.R.drawable.plenty_ic_sync,
            { (it.getSystemService(Context.POWER_SERVICE) as? PowerManager)?.isIgnoringBatteryOptimizations(it.packageName) == true },
            null, { Intent(Settings.ACTION_IGNORE_BATTERY_OPTIMIZATION_SETTINGS) },
        ),
        Perm(
            "internet", c.getString(R.string.w_perm_internet), c.getString(R.string.w_perm_internet_info), org.fossify.commons.R.drawable.plenty_ic_globe,
            { true }, null, { appDetails(it) },
        ),
    )

    /** "3 of 5 on": the line under Permissions on the main settings page. */
    fun summary(c: Context): String {
        val list = all(c)
        return c.getString(R.string.w_perm_summary, list.count { it.granted(c) }, list.size)
    }

    fun change(a: Activity, p: Perm) {
        val on = p.granted(a)
        when {
            p.id == "internet" -> PlentyDialogs.show(a, p.title, p.info, a.getString(R.string.w_ok), {})
            !on && p.request != null && p.request.all { ContextCompat.checkSelfPermission(a, it) != PackageManager.PERMISSION_GRANTED } -> {
                // asked once and said no "don't ask again": Android won't show its question again, so go to its page
                if (asked(a, p.id) && p.request.none { a.shouldShowRequestPermissionRationale(it) }) open(a, p, on)
                else {
                    markAsked(a, p.id)
                    a.requestPermissions(p.request, REQUEST)
                }
            }
            else -> open(a, p, on)
        }
    }

    private fun open(a: Activity, p: Perm, on: Boolean) {
        val where = a.getString(if (on) R.string.w_perm_turn_off else R.string.w_perm_turn_on, p.title)
        PlentyDialogs.show(a, p.title, "${p.info}\n\n$where", a.getString(R.string.w_perm_open_android), {
            runCatching { a.startActivity(p.settings(a)) }.onFailure { openAppSettings(a) }
        }, a.getString(android.R.string.cancel))
    }

    fun openAppSettings(a: Activity) = runCatching { a.startActivity(appDetails(a)) }

    private fun appDetails(c: Context) = Intent(Settings.ACTION_APPLICATION_DETAILS_SETTINGS, Uri.fromParts("package", c.packageName, null))

    private fun notificationSettings(c: Context) =
        if (Build.VERSION.SDK_INT >= 26) Intent(Settings.ACTION_APP_NOTIFICATION_SETTINGS).putExtra(Settings.EXTRA_APP_PACKAGE, c.packageName)
        else appDetails(c)

    private fun prefs(c: Context) = c.getSharedPreferences("plenty_weather_perms", Context.MODE_PRIVATE)
    private fun asked(c: Context, id: String) = prefs(c).getBoolean(id, false)
    private fun markAsked(c: Context, id: String) = prefs(c).edit().putBoolean(id, true).apply()
}
