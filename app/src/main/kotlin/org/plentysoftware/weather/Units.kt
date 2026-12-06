package org.plentysoftware.weather

import android.content.Context
import org.plentysoftware.theme.PlentyRegion
import java.util.Locale
import kotlin.math.roundToInt

/**
 * The units things are shown in. Temperature, rain and visibility follow Settings › Format (the same in every Plenty
 * app: Temperature, and Units metric or imperial). Wind and pressure have more choices than that, so they're in
 * Settings › Weather units, each following Format until changed there.
 */
class Units(
    val temp: String = C,
    val wind: String = KMH,
    val rain: String = MM,
    val pressure: String = HPA,
    val distance: String = KM,
) {
    fun temp(c: Double?): String = if (c == null) "–" else "${(if (temp == F) c * 9 / 5 + 32 else c).roundToInt()}°"

    /** Just the number, for the big reading on the top bar. */
    fun tempNumber(c: Double?): String = if (c == null) "–" else "${(if (temp == F) c * 9 / 5 + 32 else c).roundToInt()}"

    fun wind(kmh: Double?): String = if (kmh == null) "–" else when (wind) {
        MS -> "${fmt(kmh / 3.6, 1)} m/s"
        KN -> "${(kmh / 1.852).roundToInt()} kn"
        MPH -> "${(kmh / 1.609344).roundToInt()} mph"
        BFT -> "Force ${beaufort(kmh)}"
        else -> "${kmh.roundToInt()} km/h"
    }

    fun rain(mm: Double?): String = if (mm == null) "–" else when (rain) {
        IN -> "${fmt(mm / 25.4, 2)} in"
        else -> if (mm < 10 && mm != mm.roundToInt().toDouble()) "${fmt(mm, 1)} mm" else "${mm.roundToInt()} mm"
    }

    /** "1–5 mm", "up to 2 mm", or "" when there's no rain expected. */
    fun rainRange(min: Double?, max: Double?): String = when {
        max == null && min == null -> ""
        (max ?: 0.0) <= 0.0 -> ""
        min == null || min <= 0.0 -> "up to ${rain(max)}"
        min == max -> rain(min)
        else -> if (rain == IN) "${fmt(min / 25.4, 2)}–${rain(max)}" else "${min.roundToInt()}–${rain(max)}"
    }

    fun pressure(hpa: Double?): String = if (hpa == null) "–" else when (pressure) {
        INHG -> "${fmt(hpa * 0.02953, 2)} inHg"
        MMHG -> "${(hpa * 0.750062).roundToInt()} mmHg"
        else -> "${hpa.roundToInt()} hPa"
    }

    fun distance(km: Double?): String = if (km == null) "–" else when (distance) {
        MI -> if (km >= 16) "10+ mi" else "${fmt(km / 1.609344, 1)} mi"
        else -> if (km >= 10) "10+ km" else "${fmt(km, 1)} km"
    }

    companion object {
        const val C = "c"
        const val F = "f"
        const val KMH = "kmh"
        const val MS = "ms"
        const val KN = "kn"
        const val MPH = "mph"
        const val BFT = "bft"
        const val MM = "mm"
        const val IN = "in"
        const val HPA = "hpa"
        const val INHG = "inhg"
        const val MMHG = "mmhg"
        const val KM = "km"
        const val MI = "mi"
        const val DEFAULT = ""

        /** The units to show: Format's temperature and units, and Weather's own wind and pressure choices. */
        fun of(context: Context): Units {
            val p = WeatherPrefs(context)
            return pick(PlentyRegion.metric(context), PlentyRegion.fahrenheit(context), p.unitWind, p.unitPressure)
        }

        /** The units from Format ([metric], [fahrenheit]) and Weather's wind and pressure choices ("" follows Format). */
        fun pick(metric: Boolean, fahrenheit: Boolean, wind: String, pressure: String) = Units(
            temp = if (fahrenheit) F else C,
            wind = wind.ifEmpty { if (metric) KMH else MPH },
            rain = if (metric) MM else IN,
            pressure = pressure.ifEmpty { if (metric) HPA else INHG },
            distance = if (metric) KM else MI,
        )

        /**
         * Before 0.20.0 Weather had its own temperature, rain and visibility units. Once, a choice made there that
         * Format doesn't already make is carried over to Format (temperature; metric or imperial when rain and
         * visibility agree), and Weather's own copies are taken away.
         */
        fun moveToFormat(context: Context) {
            val p = context.getSharedPreferences(WeatherPrefs.FILE, Context.MODE_PRIVATE)
            if (p.getBoolean(MOVED, false)) return
            val temp = p.getString("unit_temp", "") ?: ""
            val rain = p.getString("unit_rain", "") ?: ""
            val distance = p.getString("unit_distance", "") ?: ""
            moved(temp, rain, distance, PlentyRegion.temperatureChoice(context), PlentyRegion.unitsChoice(context)).let { (t, u) ->
                t?.let { PlentyRegion.setTemperatureChoice(context, it) }
                u?.let { PlentyRegion.setUnitsChoice(context, it) }
            }
            p.edit().remove("unit_temp").remove("unit_rain").remove("unit_distance").putBoolean(MOVED, true).apply()
        }

        /** "was_": this phone only (never in a settings file or sent to another phone). */
        private const val MOVED = "was_units_moved_to_format"

        /**
         * What Format should be set to from Weather's old choices ([temp] "c"/"f", [rain] "mm"/"in", [distance]
         * "km"/"mi", "" for none), when Format hasn't been set ([formatTemp], [formatUnits] are Format's own choices):
         * (temperature or null, units or null).
         */
        fun moved(temp: String, rain: String, distance: String, formatTemp: String, formatUnits: String): Pair<String?, String?> {
            val t = if (formatTemp.isEmpty() && temp in setOf(C, F)) temp else null
            val imperial = listOf(rain == IN, distance == MI)
            val metric = listOf(rain == MM, distance == KM)
            val u = when {
                formatUnits.isNotEmpty() -> null
                imperial.any { it } && metric.none { it } -> PlentyRegion.IMPERIAL
                metric.any { it } && imperial.none { it } -> PlentyRegion.METRIC
                else -> null
            }
            return t to u
        }

        fun fmt(v: Double, places: Int) = String.format(Locale.getDefault(), "%.${places}f", v)

        fun beaufort(kmh: Double): Int = listOf(1, 6, 12, 20, 29, 39, 50, 62, 75, 89, 103, 118).indexOfFirst { kmh < it }.let { if (it < 0) 12 else it }
    }
}
