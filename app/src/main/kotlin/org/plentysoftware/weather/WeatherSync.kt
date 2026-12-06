package org.plentysoftware.weather

import android.content.Context
import android.content.SharedPreferences
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.booleanOrNull
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.contentOrNull
import kotlinx.serialization.json.jsonArray
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.jsonPrimitive
import kotlinx.serialization.json.longOrNull
import kotlinx.serialization.json.put
import org.json.JSONArray
import org.json.JSONObject
import org.plentysoftware.connect.Connect
import org.plentysoftware.connect.ConnectClient
import org.plentysoftware.connect.ConnectPull
import org.plentysoftware.connect.ConnectSync
import org.plentysoftware.settings.PlentySettingsFile
import java.util.concurrent.atomic.AtomicBoolean

/**
 * Weather on Plenty Connect (0.2.0): your places and your settings, so a new phone (or a reinstall) gets them back,
 * and two phones on the same account show the same places. The weather itself is never sent: each phone asks the
 * weather services for itself.
 *
 * Two records, yours only (nobody else in the household sees them), in the server's "weather" collection:
 *   "<your id>.places"    your places in order (not My location: that's wherever each phone is)
 *   "<your id>.settings"  Weather's settings (sources, units, tiles, notifications, radar range) and the Plenty look
 *                         (Make it yours, Accessibility, Language). Never your Open-Meteo key or server.
 *
 * The newest change wins (the server keeps the copy it replaced). The server needs to know the "weather"
 * collection: Weather asks the server what it can do (hello's features and collections, never a version number), and
 * a server that doesn't have it yet is told about plainly ("needs an update") and nothing is sent.
 */
object WeatherSync {
    const val COLL = "weather"
    const val KIND_PLACES = "places"
    const val KIND_SETTINGS = "settings"
    private const val MIN_GAP = 30_000L
    private val running = AtomicBoolean(false)
    private val json = Json { ignoreUnknownKeys = true }

    /** Set while changes from the server are put in, so they aren't counted as changes made here. */
    @Volatile
    private var applying = false

    private fun state(c: Context) = c.applicationContext.getSharedPreferences("plenty_weather_sync", Context.MODE_PRIVATE)

    // ---------------------------------------------------------------- noticing changes here

    /** Called when places change on this phone. */
    fun placesChanged(c: Context) {
        if (applying) return
        state(c).edit().putLong("places_changed", System.currentTimeMillis()).apply()
        ConnectSync.soon(c)
        org.plentysoftware.sync.PlentySync.soon(c)
    }

    /**
     * Called when a setting changes on this phone. Android tells about a change a moment after it's made, so settings
     * that just came from another phone would look like a change made here and go straight back (and back again):
     * only settings that differ from what was last sent or taken count.
     */
    fun settingsChanged(c: Context) {
        if (applying) return
        val sig = settingsSig(c)
        if (sig == state(c).getString("settings_sig", null)) return
        state(c).edit().putString("settings_sig", sig).putLong("settings_changed", System.currentTimeMillis()).apply()
        ConnectSync.soon(c, 10)
        org.plentysoftware.sync.PlentySync.soon(c)
    }

    /** Settings that aren't sent: this phone's own (which place is showing) and secrets. */
    private val LOCAL_KEYS = setOf("selected", "om_key", "om_server", "om_mode")

    private val listener = SharedPreferences.OnSharedPreferenceChangeListener { _, key ->
        // this phone's own state (first-time setup, Plenty Connect, last opened...) and secrets aren't settings to send
        if (key != null && (key in LOCAL_KEYS || PlentySettingsFile.isThisPhoneOnly(key) || PlentySettingsFile.isSecret(key))) return@OnSharedPreferenceChangeListener
        appContext?.let { settingsChanged(it) }
    }

    @Volatile
    private var appContext: Context? = null

    /** Watches Weather's settings and the Plenty look for changes (from WeatherApp). */
    fun watch(c: Context) {
        appContext = c.applicationContext
        // Android holds these listeners weakly: [listener] is kept by this object for as long as the app runs
        c.getSharedPreferences(WeatherPrefs.FILE, Context.MODE_PRIVATE).registerOnSharedPreferenceChangeListener(listener)
        c.getSharedPreferences(RadarPrefs.FILE, Context.MODE_PRIVATE).registerOnSharedPreferenceChangeListener(listener)
        c.getSharedPreferences("Prefs", Context.MODE_PRIVATE).registerOnSharedPreferenceChangeListener(listener)
    }

    // ---------------------------------------------------------------- what's sent

    fun placesData(c: Context): JSONObject = JSONObject()
        .put("kind", KIND_PLACES)
        .put("changed", state(c).getLong("places_changed", 0))
        .put("places", JSONArray(Places.all(c).filter { !it.mine }.map { Places.toJson(it).apply { remove("tz") } }))

    fun settingsData(c: Context): JSONObject {
        val weather = WeatherPrefs(c).toJson().apply { LOCAL_KEYS.forEach { remove(it) } }
        return JSONObject()
            .put("kind", KIND_SETTINGS)
            .put("changed", state(c).getLong("settings_changed", 0))
            .put("weather", weather)
            .put("look", look(c))
            .put("radarKm", RadarPrefs.km(c))
    }

    /**
     * The settings file's settings, but from the shared "Prefs" only the ones people choose (the look, region and
     * format, privacy): not Fossify's own counters (how often the app was opened), which change on their own and
     * would make every opening look like a change of settings.
     */
    private fun look(c: Context): JSONObject {
        val all = PlentySettingsFile.toJson(c)
        all.optJSONObject(PlentySettingsFile.MAIN_FILE)?.let { main ->
            val keep = JSONObject()
            main.keys().forEach { k -> if (k in org.plentysoftware.settings.PlentySettingsRules.SHARED_KINDS || k.startsWith("plenty_")) keep.put(k, main.get(k)) }
            all.put(PlentySettingsFile.MAIN_FILE, keep)
        }
        return all
    }

    /** What Weather's settings are now, without when they changed: the same settings give the same answer. */
    private fun settingsSig(c: Context): String =
        settingsData(c).apply { remove("changed") }.toString().hashCode().toString(16)

    /** Puts places from the server in: theirs replace this phone's (My location stays first). */
    fun applyPlaces(c: Context, data: JSONObject) {
        val a = data.optJSONArray("places") ?: return
        val incoming = (0 until minOf(a.length(), 200)).mapNotNull { a.optJSONObject(it)?.let(Places::fromJson)?.copy(mine = false) }
        val here = Places.all(c)
        val mine = here.filter { it.mine }
        // keep what this phone already learned about a place (its time zone)
        val merged = incoming.map { p -> here.firstOrNull { it.id == p.id }?.let { old -> p.copy(timezone = old.timezone ?: p.timezone) } ?: p }
        applying = true
        try {
            Places.save(c, mine + merged)
            here.filter { h -> !h.mine && merged.none { it.id == h.id } }.forEach { WeatherRepo.forget(c, it.id) }
            WeatherPrefs(c).selected = WeatherPrefs(c).selected.coerceIn(0, (mine.size + merged.size - 1).coerceAtLeast(0))
        } finally {
            applying = false
        }
        state(c).edit().putLong("places_changed", data.optLong("changed")).apply()
    }

    fun applySettings(c: Context, data: JSONObject) {
        applying = true
        try {
            // only Weather's own settings, as values it can use; never a key, a server or which place is showing
            data.optJSONObject("weather")?.let { w -> WeatherPrefs(c).fromJson(w) }
            data.optJSONObject("look")?.let { runCatching { PlentySettingsFile.fromJson(c, it) } }
            data.optInt("radarKm", 0).takeIf { it in RadarPrefs.RANGES }?.let { RadarPrefs.setKm(c, it) }
        } finally {
            applying = false
        }
        state(c).edit().putLong("settings_changed", data.optLong("changed")).putString("settings_sig", settingsSig(c)).apply()
        AlertWorker.schedule(c, replace = true)
        WeatherWidget.updateAll(c)
    }

    // ---------------------------------------------------------------- syncing

    /** Sync now if joined (and not just done, unless [force]). [done] gets a problem in words, or null. */
    fun maybeSync(c: Context, force: Boolean = false, done: ((String?) -> Unit)? = null) {
        val app = c.applicationContext
        val client = Connect.client(app)
        if (!client.isJoined || (!force && System.currentTimeMillis() - Connect.lastSync(app) < MIN_GAP) || !running.compareAndSet(false, true)) {
            done?.invoke(null)
            return
        }
        Thread {
            val problem = try {
                syncOnce(app, client)
                Connect.setLastSync(app, System.currentTimeMillis())
                null
            } catch (e: Exception) {
                e.message ?: e.javaClass.simpleName
            } finally {
                running.set(false)
            }
            Connect.setLastProblem(app, problem)
            done?.invoke(problem)
        }.apply { isDaemon = true; name = "weather-sync" }.start()
    }

    private fun syncOnce(c: Context, client: ConnectClient) {
        // an older server doesn't know Weather's collection yet: say so instead of failing quietly
        if (!serverHasWeather(client.hello())) throw IllegalStateException(c.getString(R.string.w_sync_needs_server))
        val me = client.personId ?: throw IllegalStateException("Not joined")
        val st = state(c)
        val ids = mapOf(KIND_PLACES to "$me.places", KIND_SETTINGS to "$me.settings")

        // 1. what changed on your other phones (or what a new phone needs): newer than this phone's copy, it's put in
        ConnectPull(c, client, "weather").pull(listOf(COLL)) { changes ->
            changes.filter { it.owner == me && it.id in ids.values }.forEach { ch ->
                val kind = ids.entries.first { it.value == ch.id }.key
                st.edit().putLong("rev_$kind", ch.rev).apply()
                if (ch.deleted || ch.data == null) return@forEach
                val data = JSONObject(ch.data.toString())
                val theirs = data.optLong("changed")
                val ours = st.getLong("${kind}_changed", 0)
                val sent = st.getLong("${kind}_sent", 0)
                // theirs is newer than anything here, or this phone has nothing of its own yet (a new phone)
                if (theirs > ours || (ours == 0L && sent == 0L)) {
                    if (kind == KIND_PLACES && Connect.sends(c, KIND_PLACES)) applyPlaces(c, data)
                    if (kind == KIND_SETTINGS && Connect.sends(c, KIND_SETTINGS)) applySettings(c, data)
                    st.edit().putLong("${kind}_sent", theirs).apply()
                }
            }
        }

        // 2. what changed here since it was last sent
        val out = ArrayList<Pair<String, JSONObject>>()
        if (Connect.sends(c, KIND_PLACES) && st.getLong("places_changed", 0) > st.getLong("places_sent", 0)) out.add(KIND_PLACES to placesData(c))
        if (Connect.sends(c, KIND_SETTINGS) && st.getLong("settings_changed", 0) > st.getLong("settings_sent", 0)) out.add(KIND_SETTINGS to settingsData(c))
        if (out.isEmpty()) return
        val body = buildJsonObject {
            put("lastWins", true)
            put("changes", JsonArray(out.map { (kind, data) ->
                buildJsonObject {
                    put("c", COLL)
                    put("id", ids.getValue(kind))
                    put("base", st.getLong("rev_$kind", 0))
                    put("share", "private")
                    put("data", json.parseToJsonElement(data.toString()))
                }
            }))
        }
        val results = client.call("POST", "/api/v1/sync", body).jsonObject["results"]?.jsonArray ?: JsonArray(emptyList())
        var refused: String? = null
        results.forEachIndexed { i, e ->
            val r = e as? JsonObject ?: return@forEachIndexed
            val (kind, data) = out.getOrNull(i) ?: return@forEachIndexed
            if (r["ok"]?.jsonPrimitive?.booleanOrNull == true) {
                st.edit().putLong("rev_$kind", r["rev"]?.jsonPrimitive?.longOrNull ?: 0).putLong("${kind}_sent", data.optLong("changed")).apply()
            } else if (refused == null) {
                // the server's own words when it gave some (see ConnectProblem), otherwise Weather's for its codes
                refused = org.plentysoftware.connect.ConnectProblem.of(r, ids.getValue(kind), COLL, "")?.message?.takeIf { it.isNotBlank() }
                    ?: refusedWords(c, (r["error"] as? kotlinx.serialization.json.JsonPrimitive)?.contentOrNull)
            }
        }
        refused?.let { throw IllegalStateException(it) }
    }

    /** Why the server didn't keep something, in plain words (its error codes, 0.20.0). */
    fun refusedWords(c: Context, error: String?): String = c.getString(
        when (error) {
            "full", "too-big" -> R.string.w_sync_full
            "private-only" -> R.string.w_sync_private_only
            "taken", "not-allowed", "forbidden" -> R.string.w_sync_not_yours
            else -> R.string.w_sync_refused
        },
    )

    /**
     * Whether the server keeps Weather's places and settings: its hello lists "weather" in its features (Plenty
     * Connect 0.20.0 and later) or its collections. Never a version number.
     */
    fun serverHasWeather(hello: JsonObject): Boolean {
        fun list(key: String) = (hello[key] as? JsonArray)?.mapNotNull { (it as? kotlinx.serialization.json.JsonPrimitive)?.contentOrNull }.orEmpty()
        return COLL in list("features") || COLL in list("collections")
    }

    /** After leaving the server: start again from nothing next time. */
    fun forget(c: Context) {
        state(c).edit().remove("rev_places").remove("rev_settings").remove("places_sent").remove("settings_sent").apply()
        ConnectPull(c, Connect.client(c), "weather").reset()
    }
}

/**
 * Sync with your other phone, or through a folder (0.20.0, Settings › Plenty Connect › Other ways to sync): the same
 * two records as Plenty Connect's, your places and your settings, kept in step between your phones. Never the weather,
 * never your Open-Meteo key or server, never which place a phone is showing. The newest change wins.
 */
object WeatherPhoneSync : org.plentysoftware.sync.PlentySyncSource {
    override val collections = listOf(WeatherSync.COLL)

    private val json = Json { ignoreUnknownKeys = true }

    override fun records(context: Context, collection: String): Map<String, JsonObject> {
        if (collection != WeatherSync.COLL) return emptyMap()
        return mapOf(
            WeatherSync.KIND_PLACES to json.parseToJsonElement(WeatherSync.placesData(context).toString()).jsonObject,
            WeatherSync.KIND_SETTINGS to json.parseToJsonElement(WeatherSync.settingsData(context).toString()).jsonObject,
        )
    }

    override fun write(context: Context, collection: String, localId: String?, data: JsonObject): String? {
        if (collection != WeatherSync.COLL) return null
        val o = JSONObject(data.toString())
        return when (o.optString("kind")) {
            WeatherSync.KIND_PLACES -> WeatherSync.KIND_PLACES.also { WeatherSync.applyPlaces(context, o) }
            WeatherSync.KIND_SETTINGS -> WeatherSync.KIND_SETTINGS.also { WeatherSync.applySettings(context, o) }
            else -> null
        }
    }

    /** Your places and settings are never deleted by another phone: the next change on either phone sends them again. */
    override fun delete(context: Context, collection: String, localId: String) {}

    /** One record each, with the same id on every phone, so both phones' places are one record (newest wins). */
    override fun sharedIdOf(context: Context, collection: String, localId: String, data: JsonObject) = localId

    override fun synced(context: Context, changed: Int) {
        if (changed > 0) WeatherWidget.updateAll(context)
    }
}
