package org.plentysoftware.weather

import android.content.Context
import org.plentysoftware.theme.PlentyRegion
import java.text.SimpleDateFormat
import java.util.Date
import java.util.Locale
import java.util.TimeZone
import kotlin.math.floor

/** The words and small sums the screens share: condition names, UV and air categories, the moon, times. */
object Words {
    fun condition(c: Condition, night: Boolean = false) = when (c) {
        Condition.CLEAR -> if (night) "Clear" else "Sunny"
        Condition.MOSTLY_CLEAR -> if (night) "Mostly clear" else "Mostly sunny"
        Condition.PARTLY_CLOUDY -> "Partly cloudy"
        Condition.CLOUDY -> "Cloudy"
        Condition.FOG -> "Fog"
        Condition.HAZE -> "Hazy"
        Condition.DUST -> "Dust"
        Condition.WIND -> "Windy"
        Condition.LIGHT_SHOWERS -> "Light showers"
        Condition.SHOWERS -> "Showers"
        Condition.RAIN -> "Rain"
        Condition.HEAVY_RAIN -> "Heavy rain"
        Condition.STORM -> "Storms"
        Condition.HAIL -> "Storms with hail"
        Condition.SNOW -> "Snow"
        Condition.FROST -> "Frost"
        Condition.CYCLONE -> "Cyclone"
        Condition.UNKNOWN -> "–"
    }

    fun uv(index: Double?): String = when {
        index == null -> ""
        index < 3 -> "Low"
        index < 6 -> "Moderate"
        index < 8 -> "High"
        index < 11 -> "Very high"
        else -> "Extreme"
    }

    /** US AQI categories. */
    fun air(index: Int?): String = when {
        index == null -> ""
        index <= 50 -> "Good"
        index <= 100 -> "Moderate"
        index <= 150 -> "Unhealthy for some"
        index <= 200 -> "Unhealthy"
        index <= 300 -> "Very unhealthy"
        else -> "Hazardous"
    }

    fun pollen(grains: Double?): String = when {
        grains == null -> "–"
        grains < 10 -> "Low"
        grains < 50 -> "Moderate"
        grains < 200 -> "High"
        else -> "Very high"
    }

    /** 0 new … 0.5 full … 1 new again (days since a known new moon over the synodic month). */
    fun moonAge(at: Long): Double {
        val synodic = 29.530588853
        val knownNew = 947182440000.0 // 2000-01-06 18:14 UTC
        val days = (at - knownNew) / 86_400_000.0
        val p = days / synodic
        return p - floor(p)
    }

    fun moonName(age: Double) = when {
        age < 0.03 || age > 0.97 -> "New moon"
        age < 0.22 -> "Waxing crescent"
        age < 0.28 -> "First quarter"
        age < 0.47 -> "Waxing gibbous"
        age < 0.53 -> "Full moon"
        age < 0.72 -> "Waning gibbous"
        age < 0.78 -> "Last quarter"
        else -> "Waning crescent"
    }

    /** How much of the moon is lit, 0–100. */
    fun moonLit(age: Double) = ((1 - Math.cos(age * 2 * Math.PI)) / 2 * 100).toInt()

    fun time(context: Context, at: Long, zone: TimeZone? = null): String {
        val f = SimpleDateFormat(if (PlentyRegion.use24Hour(context)) "HH:mm" else "h:mm a", Locale.getDefault())
        zone?.let { f.timeZone = it }
        return f.format(Date(at)).lowercase(Locale.getDefault()).replace(" ", " ")
    }

    /** A time of day from minutes after midnight, "6:30 am" or "06:30" (Format's 12 or 24-hour clock). */
    fun clock(context: Context, minutes: Int): String = clock(minutes, PlentyRegion.use24Hour(context))

    fun clock(minutes: Int, h24: Boolean): String {
        val h = (minutes / 60) % 24
        val m = minutes % 60
        return if (h24) String.format(Locale.ROOT, "%02d:%02d", h, m)
        else String.format(Locale.ROOT, "%d:%02d %s", if (h % 12 == 0) 12 else h % 12, m, if (h < 12) "am" else "pm")
    }

    /** "3 pm" / "15:00" for hour labels. */
    fun hour(context: Context, at: Long, zone: TimeZone? = null): String {
        val f = SimpleDateFormat(if (PlentyRegion.use24Hour(context)) "HH:mm" else "h a", Locale.getDefault())
        zone?.let { f.timeZone = it }
        return f.format(Date(at)).lowercase(Locale.getDefault())
    }

    fun weekday(at: Long, zone: TimeZone? = null, long: Boolean = false): String {
        val f = SimpleDateFormat(if (long) "EEEE d MMMM" else "EEE d", Locale.getDefault())
        zone?.let { f.timeZone = it }
        return f.format(Date(at))
    }

    fun ago(at: Long): String {
        val mins = ((System.currentTimeMillis() - at) / 60_000).coerceAtLeast(0)
        return when {
            mins < 1 -> "Updated just now"
            mins < 60 -> "Updated $mins min ago"
            mins < 48 * 60 -> "Updated ${mins / 60} hr ago"
            else -> "Updated ${mins / 1440} days ago"
        }
    }

    fun warningKind(kind: String) = when (kind) {
        "cyclone" -> "Cyclone"
        "storm" -> "Storm"
        "flood" -> "Flood"
        "fire" -> "Fire"
        "heat" -> "Heat"
        "wind" -> "Wind"
        "marine" -> "Marine"
        "cold" -> "Cold"
        "tsunami" -> "Tsunami"
        else -> "Warning"
    }
}
