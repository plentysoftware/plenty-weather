package org.plentysoftware.weather

import android.content.Context
import org.plentysoftware.theme.PlentyRegion
import java.util.Locale
import kotlin.math.roundToInt

/**
 * The units things are shown in. Each one defaults to the phone's region (Language and region › Units, metric or
 * imperial) and can be changed on its own in Settings › Weather units.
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

        /** The units chosen in Settings, each falling back to the phone's region. */
        fun of(context: Context): Units {
            val p = WeatherPrefs(context)
            val metric = PlentyRegion.metric(context)
            return Units(
                temp = p.unitTemp.ifEmpty { if (metric) C else F },
                wind = p.unitWind.ifEmpty { if (metric) KMH else MPH },
                rain = p.unitRain.ifEmpty { if (metric) MM else IN },
                pressure = p.unitPressure.ifEmpty { if (metric) HPA else INHG },
                distance = p.unitDistance.ifEmpty { if (metric) KM else MI },
            )
        }

        fun fmt(v: Double, places: Int) = String.format(Locale.getDefault(), "%.${places}f", v)

        fun beaufort(kmh: Double): Int = listOf(1, 6, 12, 20, 29, 39, 50, 62, 75, 89, 103, 118).indexOfFirst { kmh < it }.let { if (it < 0) 12 else it }
    }
}
