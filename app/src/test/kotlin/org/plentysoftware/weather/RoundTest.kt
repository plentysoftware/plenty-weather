package org.plentysoftware.weather

import kotlinx.serialization.json.Json
import kotlinx.serialization.json.jsonObject
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test
import org.plentysoftware.settings.PlentySettingsRules
import org.plentysoftware.settings.PlentySettingsRules.Value

/** 0.20.0: today's forecast for other Plenty apps. */
class TodayTest {
    private val place = Place("p", "Bohle Plains", "QLD 4817", -19.31, 146.73)

    private fun now(tempC: Double? = 31.4, code: Condition = Condition.PARTLY_CLOUDY, night: Boolean = false, at: Long? = 1_700_000_000_000) = Now(
        tempC = tempC, feelsC = null, humidity = null, dewPointC = null, windKmh = null, gustKmh = null, windFrom = null, windPoint = null,
        pressureHpa = null, visibilityKm = null, rainSince9amMm = null, cloudPercent = null, code = code, isNight = night, station = null, observedAt = at,
    )

    private fun day(min: Double? = 24.0, max: Double? = 33.0, rain: Int? = 70, code: Condition = Condition.STORM) = Day(
        date = 0, minC = min, maxC = max, rainChance = rain, rainMinMm = null, rainMaxMm = null, uvMax = null, windKmh = null, windFrom = null,
        humidityMin = null, humidityMax = null, sunrise = null, sunset = null, code = code, short = null, text = null, source = "BOM",
    )

    private fun weather(now: Now? = now(), days: List<Day> = listOf(day()), warnings: List<Warning> = emptyList()) = Weather(
        placeId = place.id, fetchedAt = 1_699_999_000_000, now = now, hours = emptyList(), days = days, nextHour = emptyList(),
        warnings = warnings, air = null, credits = emptyList(),
    )

    @Test fun oneRowInCelsius() {
        val r = Today.of(place, weather(), fahrenheit = false)!!
        assertEquals("Bohle Plains", r["place"])
        assertEquals(31, r["temp"])
        assertEquals(33, r["high"])
        assertEquals(24, r["low"])
        assertEquals(70, r["rain"])
        assertEquals("partly cloudy", r["summary"])
        assertEquals("C", r["unit"])
        assertEquals(1_700_000_000_000, r["updated"])
        assertNull(r["warning"])
        assertEquals(Today.COLUMNS.toSet(), r.keys)
    }

    @Test fun fahrenheitAndAWarning() {
        val wr = Warning("w1", "Severe Thunderstorm Warning for Townsville", "Severe Thunderstorm Warning", "storm", "major", null, null, null)
        val r = Today.of(place, weather(warnings = listOf(wr)), fahrenheit = true)!!
        assertEquals(89, r["temp"])   // 31.4 °C
        assertEquals(91, r["high"])   // 33 °C
        assertEquals(75, r["low"])    // 24 °C
        assertEquals("F", r["unit"])
        assertEquals("Severe Thunderstorm Warning for Townsville", r["warning"])
    }

    @Test fun missingPartsAreNullNotWrong() {
        val r = Today.of(place, weather(now = null, days = listOf(day(min = null, rain = null))), fahrenheit = false)!!
        assertNull(r["temp"])
        assertNull(r["low"])
        assertNull(r["rain"])
        // no "now": the day's own words, and when it was fetched
        assertEquals("storms", r["summary"])
        assertEquals(1_699_999_000_000, r["updated"])
    }

    @Test fun nothingYetIsNoRow() {
        assertNull(Today.of(place, weather(now = null, days = emptyList()), fahrenheit = false))
    }

    @Test fun rainIsAPercentage() {
        assertEquals(100, Today.of(place, weather(days = listOf(day(rain = 140))), false)!!["rain"])
    }
}

/** 0.20.0: temperature, rain and visibility follow Format; wind and pressure are Weather's own. */
class FormatUnitsTest {
    @Test fun followsFormat() {
        val m = Units.pick(metric = true, fahrenheit = false, wind = "", pressure = "")
        assertEquals(listOf(Units.C, Units.KMH, Units.MM, Units.HPA, Units.KM), listOf(m.temp, m.wind, m.rain, m.pressure, m.distance))
        val i = Units.pick(metric = false, fahrenheit = true, wind = "", pressure = "")
        assertEquals(listOf(Units.F, Units.MPH, Units.IN, Units.INHG, Units.MI), listOf(i.temp, i.wind, i.rain, i.pressure, i.distance))
        // metric with °F (Format allows it), knots and mmHg chosen in Weather
        val mixed = Units.pick(metric = true, fahrenheit = true, wind = Units.KN, pressure = Units.MMHG)
        assertEquals(listOf(Units.F, Units.KN, Units.MM, Units.MMHG), listOf(mixed.temp, mixed.wind, mixed.rain, mixed.pressure))
    }

    @Test fun oldChoicesMoveToFormatOnce() {
        // °F picked in Weather, Format not set: Format gets °F
        assertEquals("f" to null, Units.moved("f", "", "", "", ""))
        // Format already set: left alone
        assertEquals(null to null, Units.moved("f", "in", "mi", "c", "metric"))
        // rain and visibility agree: imperial
        assertEquals(null to "imperial", Units.moved("", "in", "mi", "", ""))
        assertEquals(null to "metric", Units.moved("", "mm", "", "", ""))
        // they disagree: nothing guessed
        assertEquals(null to null, Units.moved("", "in", "km", "", ""))
        // nothing picked: nothing changes
        assertEquals(null to null, Units.moved("", "", "", "", ""))
    }
}

/** 0.20.0: what Weather's settings may be set to from a file, another phone or Plenty Connect. */
class SettingsRulesTest {
    private val rules = WeatherPrefs.rules()

    @Test fun onlyValuesWeatherCanUse() {
        assertTrue(rules.getValue("src_forecast")("bom"))
        assertFalse(rules.getValue("src_forecast")("off"))
        assertTrue(rules.getValue("src_radar")("off"))
        assertTrue(rules.getValue("unit_wind")(""))
        assertTrue(rules.getValue("unit_wind")("bft"))
        assertFalse(rules.getValue("unit_wind")("furlongs"))
        assertTrue(rules.getValue("tiles")("wind,rain,moon"))
        assertTrue(rules.getValue("tiles")(""))
        assertFalse(rules.getValue("tiles")("wind,<script>"))
        assertTrue(rules.getValue("om_model")("best_match"))
        assertFalse(rules.getValue("om_model")("../../etc"))
        assertFalse(rules.getValue("n_places")("everyone"))
    }

    @Test fun secretsAndThisPhoneNeverTravel() {
        // the Open-Meteo key and server are never settings that travel
        assertFalse("om_key" in WeatherPrefs.DEFAULTS)
        assertFalse("om_server" in WeatherPrefs.DEFAULTS)
        assertTrue(PlentySettingsRules.isSecret("om_key"))
        assertTrue(PlentySettingsRules.isSecret("om_server"))
        // how Open-Meteo is reached can only be put back to the free service; which place shows is this phone's
        assertEquals("public", WeatherPrefs.GUARDED["om_mode"])
        assertTrue(WeatherPrefs.GUARDED.containsKey("selected"))
        assertNull(WeatherPrefs.GUARDED["selected"])
        // every setting with a text value has a rule
        WeatherPrefs.DEFAULTS.filterValues { it is String }.keys.forEach { assertNotNull(it, rules[it]) }
    }

    @Test fun aFileCantSetTheKeyOrTurnOnAPaidMode() {
        PlentySettingsRules.appTextRules = PlentySettingsRules.appTextRules + WeatherPrefs.rules()
        val incoming = mapOf(
            "om_key" to Value.Text("stolen"),
            "om_server" to Value.Text("https://evil.example"),
            "om_mode" to Value.Text("own"),
            "selected" to Value.Whole(9),
            "src_forecast" to Value.Text("om"),
            "unit_wind" to Value.Text("kn"),
            "n_every" to Value.Whole(60),
            "tiles" to Value.Text("bogus"),
        )
        val took = PlentySettingsRules.accept(mapOf("om_mode" to "public", "selected" to 0), incoming, defaults = WeatherPrefs.DEFAULTS, guarded = WeatherPrefs.GUARDED)
        assertEquals(mapOf("src_forecast" to "om", "unit_wind" to "kn", "n_every" to 60), took)
    }
}

/** 0.20.0: Share with someone, and how the server says it keeps Weather's records. */
class ShareAndServerTest {
    @Test fun aSharedPlaceComesBackWhole() {
        val p = Place("x", "Magnetic Island (Picnic Bay)", "QLD", -19.17865, 146.84321)
        val geo = PlaceShare.geo(p)
        assertTrue(geo.startsWith("geo:-19.17865,146.84321?q=-19.17865,146.84321("))
        val back = MapLinks.parse(geo)!!
        assertEquals(-19.17865, back.first, 1e-5)
        assertEquals(146.84321, back.second, 1e-5)
        assertEquals("Magnetic Island Picnic Bay", MapLinks.label(geo))
        // the share sheet's words have an OpenStreetMap link anyone can open
        val text = PlaceShare.text(p)
        assertTrue(text.startsWith("Magnetic Island (Picnic Bay), QLD\n"))
        assertTrue(text.contains("https://www.openstreetmap.org/?mlat=-19.17865&mlon=146.84321"))
    }

    @Test fun serverFeaturesNotVersions() {
        fun hello(s: String) = Json.parseToJsonElement(s).jsonObject
        assertTrue(WeatherSync.serverHasWeather(hello("""{"version":"0.20.0","features":["weather","parcels"],"collections":["notes"]}""")))
        assertTrue(WeatherSync.serverHasWeather(hello("""{"collections":["notes","weather"]}""")))
        assertFalse(WeatherSync.serverHasWeather(hello("""{"version":"9.0.0","collections":["notes"]}""")))
        assertFalse(WeatherSync.serverHasWeather(hello("""{}""")))
    }

    @Test fun clockTimes() {
        assertEquals("6:30 am", Words.clock(390, false))
        assertEquals("06:30", Words.clock(390, true))
        assertEquals("12:00 pm", Words.clock(720, false))
        assertEquals("12:05 am", Words.clock(5, false))
    }
}
