package org.plentysoftware.weather

import android.content.Context
import org.plentysoftware.share.PlentyDataSource
import org.plentysoftware.share.PlentyExport
import org.json.JSONArray
import org.json.JSONObject
import java.text.SimpleDateFormat
import java.util.Date
import java.util.Locale

/** Plenty Weather's own settings. */
class CalcPrefs(context: Context) {
    private val p = context.getSharedPreferences("plenty_calculator", Context.MODE_PRIVATE)

    var degrees: Boolean
        get() = p.getBoolean("degrees", true)
        set(v) = p.edit().putBoolean("degrees", v).apply()

    /** Decimal places to show: -1 is as many as it needs. */
    var places: Int
        get() = p.getInt("places", -1)
        set(v) = p.edit().putInt("places", v).apply()

    var grouping: Boolean
        get() = p.getBoolean("grouping", true)
        set(v) = p.edit().putBoolean("grouping", v).apply()

    var vibrate: Boolean
        get() = p.getBoolean("vibrate", true)
        set(v) = p.edit().putBoolean("vibrate", v).apply()

    var keepHistory: Boolean
        get() = p.getBoolean("keep_history", true)
        set(v) = p.edit().putBoolean("keep_history", v).apply()

    /** The scientific keys open in portrait (sideways they always show). */
    var scientific: Boolean
        get() = p.getBoolean("scientific", false)
        set(v) = p.edit().putBoolean("scientific", v).apply()

    /** The sum on screen when the app was left, so it's still there next time. */
    var keys: List<String>
        get() = p.getString("keys", null)?.let { s -> JSONArray(s).let { a -> (0 until a.length()).map { a.getString(it) } } } ?: emptyList()
        set(v) = p.edit().putString("keys", JSONArray(v).toString()).apply()

    var ans: Double
        get() = java.lang.Double.longBitsToDouble(p.getLong("ans", 0))
        set(v) = p.edit().putLong("ans", java.lang.Double.doubleToRawLongBits(v)).apply()

    val placesOrNull get() = places.takeIf { it >= 0 }
}

/** Past sums, newest first (up to [MAX]), kept on this phone only. */
object CalcHistory {
    const val MAX = 200

    class Entry(val sum: String, val keys: List<String>, val answer: Double, val at: Long)

    private fun prefs(c: Context) = c.getSharedPreferences("plenty_calculator_history", Context.MODE_PRIVATE)

    fun all(c: Context): List<Entry> = try {
        val a = JSONArray(prefs(c).getString("list", "[]"))
        // one bad entry is skipped, not the whole history
        (0 until a.length()).mapNotNull { i -> a.optJSONObject(i)?.let(::entry) }
    } catch (_: Exception) {
        emptyList()
    }

    /** The longest sum kept (as it reads on screen); a real one is far shorter. */
    private const val MAX_SUM = 2000

    /**
     * An entry from saved or imported JSON, or null if it isn't a usable one: a sum to show, a real answer (not
     * missing, not infinite), and no more keys than a sum can have.
     */
    fun entry(o: JSONObject): Entry? = try {
        val sum = o.optString("sum", "")
        val answer = if (o.has("answer")) o.getDouble("answer") else Double.NaN
        val k = o.optJSONArray("keys")
        val keys = if (k == null) emptyList() else (0 until k.length()).map { k.getString(it) }
        val at = o.optLong("at", 0L).coerceAtLeast(0L)
        if (sum.isBlank() || sum.length > MAX_SUM || answer.isNaN() || answer.isInfinite() || keys.size > Calc.MAX_KEYS || keys.any { it.length > 8 }) null
        else Entry(sum, keys, answer, at)
    } catch (_: Exception) {
        null
    }

    fun add(c: Context, e: Entry) {
        if (!CalcPrefs(c).keepHistory) return
        val list = listOf(e) + all(c).filterNot { it.sum == e.sum && it.answer == e.answer }
        save(c, list.take(MAX))
    }

    fun clear(c: Context) = save(c, emptyList())

    fun save(c: Context, list: List<Entry>) {
        prefs(c).edit().putString("list", toJson(list).toString()).apply()
    }

    fun toJson(list: List<Entry>) = JSONArray(list.map { e ->
        JSONObject().put("sum", e.sum).put("keys", JSONArray(e.keys)).put("answer", e.answer).put("at", e.at)
    })
}

/** Move your data: your history as one .json file. Bringing one in adds the sums you don't have. */
object CalcData : PlentyDataSource {
    override val appName = "Plenty Weather"
    override val kind = "history"

    private const val MAX_IMPORT = 5 * 1024 * 1024

    override fun export(context: Context) = PlentyExport(
        "plenty-weather-" + SimpleDateFormat("yyyy-MM-dd-HHmm", Locale.US).format(Date()) + ".json",
        "application/json",
        JSONObject().put("app", "calculator").put("history", CalcHistory.toJson(CalcHistory.all(context))).toString(2).toByteArray(),
    )

    override fun import(context: Context, bytes: ByteArray, name: String?): String {
        // 200 sums are a few tens of KB: anything this big isn't a calculator history
        if (bytes.size > MAX_IMPORT) throw IllegalArgumentException(context.getString(R.string.calc_import_too_big))
        val o = try {
            JSONObject(bytes.toString(Charsets.UTF_8))
        } catch (_: Exception) {
            throw IllegalArgumentException(context.getString(R.string.calc_not_history))
        }
        val a = o.optJSONArray("history") ?: throw IllegalArgumentException(context.getString(R.string.calc_not_history))
        val have = CalcHistory.all(context)
        // only the newest MAX are kept anyway, so a huge file isn't read through to the end
        val add = (0 until minOf(a.length(), CalcHistory.MAX * 5)).mapNotNull { i -> a.optJSONObject(i)?.let(CalcHistory::entry) }
            .distinctBy { it.sum to it.at }
            .filter { n -> have.none { it.sum == n.sum && it.at == n.at } }
        if (add.isEmpty()) return context.getString(R.string.calc_import_nothing)
        val kept = (have + add).sortedByDescending { it.at }.take(CalcHistory.MAX)
        CalcHistory.save(context, kept)
        // what was actually added (an old sum past the newest 200 isn't kept)
        val n = add.count { e -> kept.any { it === e } }
        return context.resources.getQuantityString(R.plurals.calc_imported, n, n)
    }
}
