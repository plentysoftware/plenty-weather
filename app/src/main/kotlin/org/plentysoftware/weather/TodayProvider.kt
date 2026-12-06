package org.plentysoftware.weather

import android.content.ContentProvider
import android.content.ContentValues
import android.content.Context
import android.database.Cursor
import android.database.MatrixCursor
import android.net.Uri
import kotlin.math.roundToInt

/**
 * Today's forecast for other Plenty apps (0.20.0): Plenty Clock reads it aloud when a morning alarm is stopped.
 *
 * content://<app id>.today/today gives one row for your first place, from the last forecast Weather already has
 * (nothing is fetched here: it's read the moment an alarm is stopped), or no rows when there's no forecast yet or
 * Settings › Privacy and security › Share today's forecast is off. Read only.
 *
 * Only apps signed with the Plenty Apps key can read it: the provider needs org.plentysoftware.permission.SHARE_TODAY,
 * a signature permission (declared the same way in every Plenty app that shares its "today").
 */
class TodayProvider : ContentProvider() {
    override fun onCreate() = true

    override fun query(uri: Uri, projection: Array<out String>?, selection: String?, selectionArgs: Array<out String>?, sortOrder: String?): Cursor? {
        val c = context ?: return null
        if (uri.pathSegments != listOf(PATH)) return null
        val columns = projection?.filter { it in Today.COLUMNS }?.toTypedArray()?.takeIf { it.isNotEmpty() } ?: Today.COLUMNS
        val cursor = MatrixCursor(columns)
        val row = try {
            Today.row(c)
        } catch (_: Exception) {
            null
        } ?: return cursor
        cursor.addRow(columns.map { row[it] })
        return cursor
    }

    override fun getType(uri: Uri): String? = if (uri.pathSegments == listOf(PATH)) "vnd.android.cursor.item/vnd.org.plentysoftware.today" else null

    override fun insert(uri: Uri, values: ContentValues?): Uri? = null

    override fun update(uri: Uri, values: ContentValues?, selection: String?, selectionArgs: Array<out String>?) = 0

    override fun delete(uri: Uri, selection: String?, selectionArgs: Array<out String>?) = 0

    companion object {
        const val PATH = "today"
    }
}

/** What [TodayProvider] shares: worked out here, apart from Android, so it's tested on its own. */
object Today {
    val COLUMNS = arrayOf("place", "temp", "high", "low", "rain", "summary", "unit", "updated", "warning")

    /** The row for the first place, or null (no place, no forecast kept, or sharing is off). Never fetches. */
    fun row(c: Context): Map<String, Any?>? {
        if (!WeatherPrefs(c).shareToday) return null
        val place = Places.all(c).firstOrNull() ?: return null
        val weather = WeatherRepo.cached(c, place) ?: return null
        return of(place, weather, Units.of(c).temp == Units.F)
    }

    /**
     * The row: [place]'s name, now's temperature, today's high and low, today's chance of rain (0–100), a few lowercase
     * words, "C" or "F", when the weather was measured or fetched (ms), and BOM's most serious warning, if any.
     */
    fun of(place: Place, w: Weather, fahrenheit: Boolean): Map<String, Any?>? {
        if (w.isEmpty) return null
        val day = w.days.firstOrNull()
        val now = w.now
        fun t(c: Double?) = c?.let { (if (fahrenheit) it * 9 / 5 + 32 else it).roundToInt() }
        val code = now?.code?.takeIf { it != Condition.UNKNOWN } ?: day?.code ?: Condition.UNKNOWN
        return mapOf(
            "place" to place.name,
            "temp" to t(now?.tempC ?: w.hours.firstOrNull()?.tempC),
            "high" to t(day?.maxC),
            "low" to t(day?.minC),
            "rain" to day?.rainChance?.coerceIn(0, 100),
            "summary" to (if (code == Condition.UNKNOWN) null else Words.condition(code, now?.isNight ?: false).lowercase()),
            "unit" to if (fahrenheit) "F" else "C",
            "updated" to (now?.observedAt?.takeIf { it > 0 } ?: w.fetchedAt),
            "warning" to w.warnings.firstOrNull()?.title,
        )
    }
}
