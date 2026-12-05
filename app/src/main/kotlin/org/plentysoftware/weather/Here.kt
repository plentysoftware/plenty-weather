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
 *
 * 0.2.0, faster: a position the phone already has from the last half hour is used straight away (the weather
 * doesn't change across a suburb). Otherwise every location source the phone has (fused, network, GPS) is asked at
 * the same time and the first answer wins: 0.1.0 asked only one, often GPS, which can take a long time indoors.
 */
object Here {
    /** How old a position the phone already has can be and still be used straight away. */
    const val RECENT_MS = 30 * 60_000L

    /** A position this old or newer is good enough to start with while a fresh one is found. */
    const val STALE_OK_MS = 24 * 60 * 60_000L

    fun allowed(c: Context) =
        ContextCompat.checkSelfPermission(c, Manifest.permission.ACCESS_COARSE_LOCATION) == PackageManager.PERMISSION_GRANTED

    /** Whether the phone's location is turned on at all (Settings › Location). */
    fun locationOn(c: Context): Boolean {
        val lm = c.getSystemService(Context.LOCATION_SERVICE) as? LocationManager ?: return false
        return if (Build.VERSION.SDK_INT >= 28) lm.isLocationEnabled else providers(lm).isNotEmpty()
    }

    private fun providers(lm: LocationManager) = listOf("fused", LocationManager.NETWORK_PROVIDER, LocationManager.GPS_PROVIDER)
        .filter { runCatching { lm.isProviderEnabled(it) }.getOrDefault(false) }

    /** The newest position the phone already has, however old (null if none). */
    @SuppressLint("MissingPermission")
    fun lastKnown(c: Context): Location? {
        if (!allowed(c)) return null
        val lm = c.getSystemService(Context.LOCATION_SERVICE) as? LocationManager ?: return null
        return (providers(lm) + LocationManager.PASSIVE_PROVIDER)
            .mapNotNull { runCatching { lm.getLastKnownLocation(it) }.getOrNull() }
            .maxByOrNull { it.time }
    }

    /**
     * The phone's location once, or the best it had after [timeoutMs] (null if nothing at all). Calls back on the
     * main thread. [quick]: a position from the last half hour is answered straight away.
     */
    @SuppressLint("MissingPermission")
    fun find(c: Context, timeoutMs: Long = 12_000, quick: Boolean = true, done: (Location?) -> Unit) {
        if (!allowed(c)) return done(null)
        val lm = c.getSystemService(Context.LOCATION_SERVICE) as? LocationManager ?: return done(null)
        val providers = providers(lm)
        val last = lastKnown(c)
        if (quick && last != null && System.currentTimeMillis() - last.time < RECENT_MS) return done(last)
        if (providers.isEmpty()) return done(last)
        val main = Handler(Looper.getMainLooper())
        var answered = false
        val listeners = ArrayList<LocationListener>()
        fun answer(l: Location?) {
            if (answered) return
            answered = true
            listeners.forEach { runCatching { lm.removeUpdates(it) } }
            // nothing fresh came: a position from the last day is still far better than none
            done(l ?: last?.takeIf { System.currentTimeMillis() - it.time < STALE_OK_MS })
        }
        main.postDelayed({ answer(null) }, timeoutMs)
        val executor = Executors.newSingleThreadExecutor()
        providers.forEach { provider ->
            try {
                if (Build.VERSION.SDK_INT >= 30) {
                    lm.getCurrentLocation(provider, null, executor) { l -> if (l != null) main.post { answer(l) } }
                } else {
                    val listener = object : LocationListener {
                        override fun onLocationChanged(location: Location) = answer(location)
                        @Deprecated("Deprecated in Java")
                        override fun onStatusChanged(provider: String?, status: Int, extras: android.os.Bundle?) {}
                        override fun onProviderEnabled(provider: String) {}
                        override fun onProviderDisabled(provider: String) {}
                    }
                    listeners.add(listener)
                    @Suppress("DEPRECATION")
                    lm.requestSingleUpdate(provider, listener, Looper.getMainLooper())
                }
            } catch (_: Exception) {
            }
        }
        main.postDelayed({ executor.shutdown() }, timeoutMs + 1000)
    }

    /** A name for where the phone is: BOM's nearest place in Australia, the phone's geocoder elsewhere. */
    fun name(c: Context, lat: Double, lon: Double): Pair<String, String>? = named(c, lat, lon)?.let { it.first to it.second }

    /**
     * A name for a point and, in Australia, BOM's place for it (its geohash, so the first weather fetch doesn't have
     * to look it up again). Off the main thread; gives up after a few seconds (the place is then named later).
     */
    fun named(c: Context, lat: Double, lon: Double): Triple<String, String, String?>? {
        if (Geo.inAustralia(lat, lon)) {
            Bom.nearest(lat, lon)?.let { return Triple(it.name, it.state, it.geohash) }
        }
        return try {
            if (Build.VERSION.SDK_INT >= 33 && !android.location.Geocoder.isPresent()) return null
            @Suppress("DEPRECATION")
            val a = android.location.Geocoder(c).getFromLocation(lat, lon, 1)?.firstOrNull() ?: return null
            Triple(a.locality ?: a.subAdminArea ?: a.adminArea ?: return null, listOfNotNull(a.adminArea, a.countryName).distinct().joinToString(", "), null)
        } catch (_: Exception) {
            null
        }
    }
}
