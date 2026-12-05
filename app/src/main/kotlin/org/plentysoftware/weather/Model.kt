package org.plentysoftware.weather

/**
 * The weather for one place, put together from every source it was asked of. Everything is kept in the units the
 * sources send (°C, km/h, mm, hPa, km) and converted only when shown ([Units]). Anything a source didn't send is null,
 * so the screen can leave that line out rather than show a wrong value.
 */
data class Weather(
    val placeId: String,
    /** When this was fetched (ms). */
    val fetchedAt: Long,
    val now: Now?,
    val hours: List<Hour>,
    val days: List<Day>,
    /** The next hour in 15-minute steps, when a source has it. */
    val nextHour: List<Quarter>,
    val warnings: List<Warning>,
    val air: Air?,
    /** Where each part came from, for the line at the bottom of Today and the sources page. */
    val credits: List<String>,
    /** Parts that couldn't be fetched this time (shown as a small note, older values kept where there are any). */
    val problems: List<String> = emptyList(),
) {
    /** Nothing to show yet: no conditions, no hours, no days (every source failed, or none has answered yet). */
    val isEmpty: Boolean get() = now == null && hours.isEmpty() && days.isEmpty()
}

data class Now(
    val tempC: Double?,
    val feelsC: Double?,
    val humidity: Int?,
    val dewPointC: Double?,
    val windKmh: Double?,
    val gustKmh: Double?,
    /** Degrees the wind comes from, 0 = north. */
    val windFrom: Double?,
    /** "ESE" and so on, when the source gives a compass point instead of degrees. */
    val windPoint: String?,
    val pressureHpa: Double?,
    val visibilityKm: Double?,
    val rainSince9amMm: Double?,
    val cloudPercent: Int?,
    val code: Condition,
    val isNight: Boolean,
    /** "BOM Townsville Airport": kept for the Sources page, never shown on the top bar. */
    val station: String?,
    /** When the source measured it (ms), for "Updated 2 min ago". */
    val observedAt: Long?,
)

data class Hour(
    val at: Long,
    val tempC: Double?,
    val feelsC: Double?,
    val rainChance: Int?,
    val rainMm: Double?,
    val windKmh: Double?,
    val gustKmh: Double?,
    val windFrom: Double?,
    val humidity: Int?,
    val uv: Double?,
    val code: Condition,
    val isNight: Boolean,
)

data class Day(
    /** Local midnight of the day (ms). */
    val date: Long,
    val minC: Double?,
    val maxC: Double?,
    val rainChance: Int?,
    val rainMinMm: Double?,
    val rainMaxMm: Double?,
    val uvMax: Double?,
    val windKmh: Double?,
    val windFrom: Double?,
    val humidityMin: Int?,
    val humidityMax: Int?,
    val sunrise: Long?,
    val sunset: Long?,
    val code: Condition,
    /** "Partly cloudy." */
    val short: String?,
    /** The forecaster's written outlook for the day, when the source has one (BOM). */
    val text: String?,
    /** "BOM" or "Models": which source this day came from. */
    val source: String,
    /** When UV is 3 or more: protect from / until (ms). */
    val sunProtectFrom: Long? = null,
    val sunProtectTo: Long? = null,
    /** BOM's fire danger rating for the day ("High", "Extreme"…), Australia only. */
    val fireDanger: String? = null,
)

data class Quarter(val at: Long, val rainMm: Double)

data class Warning(
    val id: String,
    val title: String,
    val short: String,
    /** What kind of warning: storm, cyclone, flood, fire, heat, wind, marine, other. */
    val kind: String,
    /** "major" or "minor" as BOM sends it; emergency warnings are major. */
    val level: String,
    val issued: Long?,
    val expires: Long?,
    val phase: String?,
    /** The full text, fetched when the warning is opened. */
    val message: String? = null,
    val area: String? = null,
)

data class Air(
    /** The European AQI Open-Meteo works out (0–20 good … 100+ extremely poor), or the US AQI. */
    val index: Int?,
    val pm25: Double?,
    val pm10: Double?,
    val ozone: Double?,
    /** Pollen counts (grains/m³). Open-Meteo only has these for Europe: null elsewhere. */
    val pollenGrass: Double?,
    val pollenTree: Double?,
    val pollenWeed: Double?,
)

/** Weather conditions, as both sources' codes boil down to. */
enum class Condition {
    CLEAR, MOSTLY_CLEAR, PARTLY_CLOUDY, CLOUDY, FOG, HAZE, DUST, WIND, LIGHT_SHOWERS, SHOWERS, RAIN, HEAVY_RAIN,
    STORM, HAIL, SNOW, FROST, CYCLONE, UNKNOWN;

    companion object {
        /** BOM's icon_descriptor words. */
        fun fromBom(d: String?): Condition = when (d?.lowercase()?.trim()) {
            "sunny", "clear" -> CLEAR
            "mostly_sunny" -> MOSTLY_CLEAR
            "partly_cloudy" -> PARTLY_CLOUDY
            "cloudy" -> CLOUDY
            "hazy", "haze" -> HAZE
            "fog" -> FOG
            "dust" -> DUST
            "windy" -> WIND
            "light_shower", "light_showers" -> LIGHT_SHOWERS
            "shower", "showers" -> SHOWERS
            "light_rain", "rain" -> RAIN
            "heavy_shower", "heavy_showers", "heavy_rain" -> HEAVY_RAIN
            "storm", "storms" -> STORM
            "hail" -> HAIL
            "snow" -> SNOW
            "frost" -> FROST
            "cyclone", "tropical_cyclone" -> CYCLONE
            else -> UNKNOWN
        }

        /** WMO weather codes, as Open-Meteo sends them. */
        fun fromWmo(code: Int?): Condition = when (code) {
            0 -> CLEAR
            1 -> MOSTLY_CLEAR
            2 -> PARTLY_CLOUDY
            3 -> CLOUDY
            45, 48 -> FOG
            51, 53, 56, 80 -> LIGHT_SHOWERS
            55, 57, 81 -> SHOWERS
            61, 63, 66 -> RAIN
            65, 67, 82 -> HEAVY_RAIN
            71, 73, 75, 77, 85, 86 -> SNOW
            95 -> STORM
            96, 99 -> HAIL
            else -> UNKNOWN
        }
    }
}

/** A place the weather is shown for. [mine] is "My location", which moves with the phone. */
data class Place(
    val id: String,
    val name: String,
    /** "QLD", "Victoria, Australia": the line under the name. */
    val area: String,
    val lat: Double,
    val lon: Double,
    val mine: Boolean = false,
    /** BOM's geohash for this place (Australia only), found by searching BOM. */
    val geohash: String? = null,
    /** "Australia/Brisbane". */
    val timezone: String? = null,
) {
    val inAustralia get() = Geo.inAustralia(lat, lon)
}
