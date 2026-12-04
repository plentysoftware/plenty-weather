package org.plentysoftware.weather

import android.Manifest
import android.annotation.SuppressLint
import android.content.Context
import android.content.pm.PackageManager
import android.location.Location
import android.location.LocationListener
import android.location.LocationManager
import android.os.Build
import android.os.Handler
import android.os.Looper
import androidx.core.content.ContextCompat
import java.util.concurrent.Executors

/**
 * "My location", from the phone's own location (no Google services needed). Only the rough location is asked
 * for, it's only looked up while the app is open, and it never leaves the phone except as the place the weather is
 * asked about.
 */
object Here {
    fun allowed(c: Context) =
        ContextCompat.checkSelfPermission(c, Manifest.permission.ACCESS_COARSE_LOCATION) == PackageManager.PERMISSION_GRANTED

    /** The phone's location once, or null after [timeoutMs]. Calls back on the main thread. */
    @SuppressLint("MissingPermission")
    fun find(c: Context, timeoutMs: Long = 15_000, done: (Location?) -> Unit) {
        if (!allowed(c)) return done(null)
        val lm = c.getSystemService(Context.LOCATION_SERVICE) as? LocationManager ?: return done(null)
        val providers = listOf("fused", LocationManager.NETWORK_PROVIDER, LocationManager.GPS_PROVIDER)
            .filter { runCatching { lm.isProviderEnabled(it) }.getOrDefault(false) }
        val last = providers.mapNotNull { runCatching { lm.getLastKnownLocation(it) }.getOrNull() }.maxByOrNull { it.time }
        // a fix from the last 10 minutes is good enough for the weather
        if (last != null && System.currentTimeMillis() - last.time < 10 * 60_000) return done(last)
        val provider = providers.firstOrNull() ?: return done(last)
        val main = Handler(Looper.getMainLooper())
        var answered = false
        fun answer(l: Location?) {
            if (answered) return
            answered = true
            done(l ?: last)
        }
        main.postDelayed({ answer(null) }, timeoutMs)
        try {
            if (Build.VERSION.SDK_INT >= 30) {
                lm.getCurrentLocation(provider, null, Executors.newSingleThreadExecutor()) { l -> main.post { answer(l) } }
            } else {
                @Suppress("DEPRECATION")
                lm.requestSingleUpdate(provider, object : LocationListener {
                    override fun onLocationChanged(location: Location) = answer(location)
                    @Deprecated("Deprecated in Java")
                    override fun onStatusChanged(provider: String?, status: Int, extras: android.os.Bundle?) {}
                    override fun onProviderEnabled(provider: String) {}
                    override fun onProviderDisabled(provider: String) {}
                }, Looper.getMainLooper())
            }
        } catch (_: Exception) {
            answer(null)
        }
    }

    /** A name for where the phone is: BOM's nearest place in Australia, the phone's geocoder elsewhere. */
    fun name(c: Context, lat: Double, lon: Double): Pair<String, String>? {
        if (Geo.inAustralia(lat, lon)) {
            Bom.nearest(lat, lon)?.let { return it.name to it.state }
        }
        return try {
            @Suppress("DEPRECATION")
            val a = android.location.Geocoder(c).getFromLocation(lat, lon, 1)?.firstOrNull() ?: return null
            (a.locality ?: a.subAdminArea ?: a.adminArea ?: return null) to listOfNotNull(a.adminArea, a.countryName).distinct().joinToString(", ")
        } catch (_: Exception) {
            null
        }
    }
}
