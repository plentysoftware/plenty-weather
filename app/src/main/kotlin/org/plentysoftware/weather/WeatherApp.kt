package org.plentysoftware.weather

import android.content.Context
import org.json.JSONArray
import org.json.JSONObject
import org.plentysoftware.bin.PlentyBin
import org.plentysoftware.share.PlentyDataSource
import org.plentysoftware.share.PlentyExport
import java.text.SimpleDateFormat
import java.util.Date
import java.util.Locale

/**
 * Plenty Weather's application. The weather comes straight from the weather services; Plenty Connect (0.2.0) and
 * your other phone (0.20.0, [WeatherPhoneSync]) get your places and settings, never the weather ([WeatherSync]).
 */
class WeatherApp : org.fossify.commons.FossifyApp() {
    override fun onCreate() {
        super.onCreate()
        Net.userAgent = "PlentyWeather/${BuildConfig.VERSION_NAME} (+https://apps.plentysoftware.org/weather/)"
        // Weather's own settings files, with every setting's default, for settings files, Move your data and sync
        WeatherPrefs.register()
        Units.moveToFormat(this)
        org.plentysoftware.share.PlentyData.app = WeatherData
        // Weather keeps its places and settings on Plenty Connect its own way ("<person>.settings" in weather)
        org.plentysoftware.connect.ConnectSettingsCopy.enabled = false
        org.plentysoftware.welcome.PlentyWelcome.connectKinds = listOf(
            WeatherSync.KIND_PLACES to getString(R.string.w_sync_places),
            WeatherSync.KIND_SETTINGS to getString(R.string.w_sync_settings),
        )
        org.plentysoftware.connect.ConnectSync.register(this) { c, force, done -> WeatherSync.maybeSync(c, force, done) }
        org.plentysoftware.connect.Connect.onLeft = { c -> WeatherSync.forget(c) }
        WeatherSync.watch(this)
        // Settings › Plenty Connect › Other ways to sync: your places and settings with your other phone, or a folder
        org.plentysoftware.sync.PlentySync.register(this, WeatherPhoneSync)
        org.plentysoftware.welcome.PlentyWelcome.privacyNote = getString(R.string.w_privacy_title) to getString(R.string.w_privacy)
        PlentyBin.restorers[Places.BIN_KIND] = { c, e -> Places.restore(c, e.data) }
        Notify.channels(this)
    }
}

/** Your data: your places and Weather's settings as one .json file. Bringing one in adds the places you don't have. */
object WeatherData : PlentyDataSource {
    override val appName = "Plenty Weather"
    override val kind = "places"
    private const val MAX_IMPORT = 2 * 1024 * 1024

    override fun export(context: Context) = PlentyExport(
        "plenty-weather-" + SimpleDateFormat("yyyy-MM-dd-HHmm", Locale.US).format(Date()) + ".json",
        "application/json",
        JSONObject()
            .put("app", "weather").put("version", 1)
            .put("places", JSONArray(Places.all(context).filter { !it.mine }.map(Places::toJson)))
            .put("settings", WeatherPrefs(context).toJson())
            .toString(2).toByteArray(),
    )

    override fun import(context: Context, bytes: ByteArray, name: String?): String {
        if (bytes.size > MAX_IMPORT) throw IllegalArgumentException(context.getString(R.string.w_import_not_weather))
        val o = try {
            JSONObject(bytes.toString(Charsets.UTF_8))
        } catch (_: Exception) {
            throw IllegalArgumentException(context.getString(R.string.w_import_not_weather))
        }
        if (o.optString("app") != "weather") throw IllegalArgumentException(context.getString(R.string.w_import_not_weather))
        val have = Places.all(context)
        val a = o.optJSONArray("places") ?: JSONArray()
        var added = 0
        for (i in 0 until minOf(a.length(), 200)) {
            val p = a.optJSONObject(i)?.let(Places::fromJson)?.copy(mine = false) ?: continue
            if (have.none { Geo.km(it.lat, it.lon, p.lat, p.lon) < 2 }) {
                Places.add(context, p.copy(id = ""))
                added++
            }
        }
        // only Weather's own settings, as values it can use (never a key, a server or which place is showing)
        o.optJSONObject("settings")?.let { s -> WeatherPrefs(context).fromJson(s) }
        return context.resources.getQuantityString(R.plurals.w_imported, added, added)
    }
}
