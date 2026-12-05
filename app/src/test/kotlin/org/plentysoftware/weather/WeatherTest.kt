package org.plentysoftware.weather

import org.json.JSONArray
import org.json.JSONObject
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test
import java.time.Instant
import java.time.ZoneId
import java.time.ZoneOffset
import java.time.ZonedDateTime

class GeoTest {
    @Test fun geohashMatchesTheReference() {
        // the example from the geohash specification
        assertEquals("u4pruydqqvj", Geo.geohash(57.64911, 10.40744, 11))
        // Bohle Plains, Townsville
        assertEquals("rk864u", Geo.geohash(-19.31, 146.73, 6))
    }

    @Test fun australia() {
        assertTrue(Geo.inAustralia(-19.31, 146.73))
        assertTrue(Geo.inAustralia(-42.88, 147.33))
        assertTrue(!Geo.inAustralia(51.5, -0.12))
        assertTrue(!Geo.inAustralia(-36.85, 174.76)) // Auckland
    }

    @Test fun parsesPlacesFromTextAndLinks() {
        assertEquals(-19.31 to 146.73, Geo.parse("-19.31, 146.73"))
        assertEquals(-19.31 to 146.73, Geo.parse("geo:-19.31,146.73?z=12"))
        assertEquals(-19.31 to 146.73, Geo.parse("geo:0,0?q=-19.31,146.73(Home)"))
        assertEquals(-27.47 to 153.02, Geo.parse("https://www.google.com/maps/place/Brisbane/@-27.47,153.02,12z"))
        assertEquals(-27.4698 to 153.0251, Geo.parse("https://www.openstreetmap.org/#map=12/-27.4698/153.0251"))
        assertEquals(-33.8688 to 151.2093, Geo.parse("https://maps.google.com/?q=-33.8688,151.2093"))
        assertNull(Geo.parse("Bohle Plains"))
        assertNull(Geo.parse("0, 0"))
        assertNull(Geo.parse("123, 456"))
    }

    @Test fun compass() {
        assertEquals("N", Geo.compass(0.0))
        assertEquals("ESE", Geo.compass(112.0))
        assertEquals("N", Geo.compass(359.0))
        assertEquals(112.5, Geo.degrees("ESE")!!, 0.01)
        assertNull(Geo.degrees("nonsense"))
    }
}

class UnitsTest {
    @Test fun converts() {
        val m = Units()
        assertEquals("31°", m.temp(31.2))
        assertEquals("24 km/h", m.wind(24.0))
        assertEquals("1008 hPa", m.pressure(1008.3))
        assertEquals("10+ km", m.distance(24.0))
        assertEquals("–", m.temp(null))
        val i = Units(Units.F, Units.MPH, Units.IN, Units.INHG, Units.MI)
        assertEquals("88°", i.temp(31.0))
        assertEquals("15 mph", i.wind(24.0))
        assertTrue(i.rain(25.4).startsWith("1"))
        assertEquals("Force 4", Units(wind = Units.BFT).wind(24.0))
    }

    @Test fun rainRanges() {
        val m = Units()
        assertEquals("", m.rainRange(0.0, 0.0))
        assertEquals("up to 2 mm", m.rainRange(0.0, 2.0))
        assertEquals("1–5 mm", m.rainRange(1.0, 5.0))
        assertEquals("", m.rainRange(null, null))
    }
}

class BomTest {
    private val zone = ZoneId.of("Australia/Brisbane")

    @Test fun observations() {
        val json = """{"metadata":{"response_timestamp":"2020-12-24T07:56:38Z","issue_time":"2020-12-24T07:51:01Z"},
            "data":{"temp":25.2,"temp_feels_like":20,"wind":{"speed_kilometre":22,"speed_knot":12,"direction":"WNW"},
            "gust":{"speed_kilometre":26,"speed_knot":14},"rain_since_9am":0,"humidity":28,
            "station":{"bom_id":"070351","name":"Canberra","distance":7204}}}"""
        val n = Bom.parseObservations(json, false)!!
        assertEquals(25.2, n.tempC!!, 0.01)
        assertEquals(22.0, n.windKmh!!, 0.01)
        assertEquals(26.0, n.gustKmh!!, 0.01)
        assertEquals("WNW", n.windPoint)
        assertEquals(292.5, n.windFrom!!, 0.01)
        assertEquals(28, n.humidity)
        assertEquals("Canberra", n.station)
        assertEquals(Instant.parse("2020-12-24T07:51:01Z").toEpochMilli(), n.observedAt)
    }

    @Test fun observationsWithGaps() {
        // a station that sends nothing but the temperature
        val n = Bom.parseObservations("""{"data":{"temp":30,"wind":null,"humidity":null}}""", true)!!
        assertEquals(30.0, n.tempC!!, 0.01)
        assertNull(n.windKmh)
        assertNull(n.humidity)
        assertNull(Bom.parseObservations("""{"metadata":{}}""", false))
    }

    @Test fun daily() {
        val json = """{"data":[{"rain":{"amount":{"min":0,"max":null,"units":"mm"},"chance":5},
            "uv":{"category":"veryhigh","end_time":"2020-11-07T05:30:00Z","max_index":9,"start_time":"2020-11-06T22:00:00Z"},
            "astronomical":{"sunrise_time":"2020-11-06T18:56:27Z","sunset_time":"2020-11-07T08:40:29Z"},
            "date":"2020-11-06T14:00:00Z","temp_max":21,"temp_min":null,
            "extended_text":"Partly cloudy. Light winds.","icon_descriptor":"mostly_sunny","short_text":"Partly cloudy.","fire_danger":"High"},
            {"rain":{"amount":{"min":1,"max":5,"units":"mm"},"chance":60},"uv":{"max_index":12},"date":"2020-11-07T14:00:00Z",
            "temp_max":30,"temp_min":22,"icon_descriptor":"storm","short_text":"Storms."}]}"""
        val d = Bom.parseDaily(json, zone)
        assertEquals(2, d.size)
        assertEquals(21.0, d[0].maxC!!, 0.01)
        assertNull(d[0].minC)
        assertEquals(Condition.MOSTLY_CLEAR, d[0].code)
        assertEquals("High", d[0].fireDanger)
        assertEquals(9.0, d[0].uvMax!!, 0.01)
        assertEquals("BOM", d[0].source)
        // the 14:00 UTC date is Brisbane's midnight of the 7th
        assertEquals(java.time.LocalDate.of(2020, 11, 7), Instant.ofEpochMilli(d[0].date).atZone(zone).toLocalDate())
        assertEquals(Condition.STORM, d[1].code)
        assertEquals(1.0, d[1].rainMinMm!!, 0.01)
        assertEquals(5.0, d[1].rainMaxMm!!, 0.01)
    }

    @Test fun warnings() {
        val json = """{"data":[
            {"id":"QLD_PW014_IDQ21035","type":"severe_thunderstorm_warning","title":"Severe Thunderstorm Warning for Townsville",
             "short_title":"Severe Thunderstorm Warning","state":"QLD","warning_group_type":"major","issue_time":"2026-12-05T03:52:00Z",
             "expiry_time":"2099-12-05T10:00:00Z","phase":"new"},
            {"id":"QLD_TC","type":"tropical_cyclone_watch","title":"Tropical Cyclone Watch","short_title":"Cyclone Watch",
             "state":"QLD","warning_group_type":"major","phase":"update"},
            {"id":"OLD","type":"flood_watch","title":"Flood Watch","short_title":"Flood Watch","phase":"cancelled"}]}"""
        val w = Bom.parseWarnings(json)
        assertEquals(2, w.size)
        assertEquals("storm", w[0].kind)
        assertEquals("major", w[0].level)
        assertEquals("cyclone", w[1].kind)
    }

    @Test fun warningTextIsPlainWords() {
        val json = """{"data":{"message":"<p>For people in <b>Townsville</b>.</p><ul><li>Damaging winds</li><li>Hail</li></ul>&amp; more"}}"""
        val t = Bom.parseWarningText(json)!!
        assertTrue(t.contains("For people in Townsville."))
        assertTrue(t.contains("• Damaging winds"))
        assertTrue(t.contains("& more"))
        assertTrue(!t.contains("<"))
    }

    @Test fun search() {
        val f = Bom.parseSearch("""{"data":[{"geohash":"rk864uf","id":"Bohle Plains-rk864uf","name":"Bohle Plains","postcode":"4817","state":"QLD"},{"geohash":"","name":"x"}]}""")
        assertEquals(1, f.size)
        assertEquals("rk864uf", f[0].geohash)
        assertEquals("4817", f[0].postcode)
    }

    @Test fun conditions() {
        assertEquals(Condition.CLEAR, Condition.fromBom("sunny"))
        assertEquals(Condition.HEAVY_RAIN, Condition.fromBom("heavy_shower"))
        assertEquals(Condition.UNKNOWN, Condition.fromBom(null))
        assertEquals(Condition.STORM, Condition.fromWmo(95))
        assertEquals(Condition.HAIL, Condition.fromWmo(99))
        assertEquals(Condition.UNKNOWN, Condition.fromWmo(null))
    }
}

/** Builds Open-Meteo answers around the current time, so what's "now" stays now. */
object Samples {
    val hourMs = 3600_000L
    val now = System.currentTimeMillis() / hourMs * hourMs

    fun openMeteo(zone: ZoneId = ZoneId.of("Australia/Brisbane")): String {
        val hours = (0 until 48).map { now / 1000 + it * 3600 }
        val today = ZonedDateTime.now(zone).toLocalDate()
        val days = (0 until 14).map { today.plusDays(it.toLong()).atStartOfDay(zone).toEpochSecond() }
        val q = (0 until 8).map { now / 1000 + it * 900 }
        return JSONObject()
            .put("timezone", zone.id)
            .put("current", JSONObject().put("time", now / 1000).put("temperature_2m", 31.4).put("apparent_temperature", 35.0)
                .put("relative_humidity_2m", 62).put("dew_point_2m", 23.1).put("is_day", 1).put("weather_code", 2)
                .put("cloud_cover", 40).put("pressure_msl", 1008.2).put("wind_speed_10m", 20.0).put("wind_direction_10m", 112)
                .put("wind_gusts_10m", 41.0).put("visibility", 24140.0))
            .put("hourly", JSONObject().put("time", JSONArray(hours))
                .put("temperature_2m", JSONArray(hours.indices.map { 30.0 - it * 0.1 }))
                .put("apparent_temperature", JSONArray(hours.indices.map { 33.0 }))
                .put("precipitation_probability", JSONArray(hours.indices.map { if (it in 1..3) 70 else 10 }))
                .put("precipitation", JSONArray(hours.indices.map { 0.0 }))
                .put("weather_code", JSONArray(hours.indices.map { 95 }))
                .put("wind_speed_10m", JSONArray(hours.indices.map { 15.0 }))
                .put("wind_direction_10m", JSONArray(hours.indices.map { 120 }))
                .put("wind_gusts_10m", JSONArray(hours.indices.map { 30.0 }))
                .put("relative_humidity_2m", JSONArray(hours.indices.map { 70 }))
                .put("uv_index", JSONArray(hours.indices.map { 5.0 }))
                .put("is_day", JSONArray(hours.indices.map { 1 })))
            .put("daily", JSONObject().put("time", JSONArray(days))
                .put("weather_code", JSONArray(days.indices.map { 3 }))
                .put("temperature_2m_max", JSONArray(days.indices.map { 33.0 }))
                .put("temperature_2m_min", JSONArray(days.indices.map { 23.0 }))
                .put("precipitation_sum", JSONArray(days.indices.map { 2.0 }))
                .put("precipitation_probability_max", JSONArray(days.indices.map { 40 }))
                .put("uv_index_max", JSONArray(days.indices.map { 11.5 }))
                .put("wind_speed_10m_max", JSONArray(days.indices.map { 25.0 }))
                .put("wind_direction_10m_dominant", JSONArray(days.indices.map { 110 }))
                .put("sunrise", JSONArray(days.map { it + 5 * 3600 }))
                .put("sunset", JSONArray(days.map { it + 18 * 3600 }))
                .put("relative_humidity_2m_min", JSONArray(days.indices.map { 50 }))
                .put("relative_humidity_2m_max", JSONArray(days.indices.map { 90 })))
            .put("minutely_15", JSONObject().put("time", JSONArray(q)).put("precipitation", JSONArray(q.indices.map { if (it >= 2) 0.6 else 0.0 })))
            .toString()
    }

    fun bomDaily(zone: ZoneId = ZoneId.of("Australia/Brisbane")): String {
        val today = ZonedDateTime.now(zone).toLocalDate()
        val a = JSONArray()
        for (i in 0 until 7) {
            val midnight = today.plusDays(i.toLong()).atStartOfDay(zone).withZoneSameInstant(ZoneOffset.UTC).toInstant().toString()
            a.put(JSONObject().put("date", midnight).put("temp_max", 34).put("temp_min", if (i == 0) JSONObject.NULL else 22)
                .put("icon_descriptor", "storm").put("short_text", "Storms.").put("extended_text", "Hot and humid. Storms likely.")
                .put("rain", JSONObject().put("chance", 80).put("amount", JSONObject().put("min", 1).put("max", 10))))
        }
        return JSONObject().put("data", a).toString()
    }
}

class OpenMeteoTest {
    @Test fun forecast() {
        val f = OpenMeteo.parseForecast(Samples.openMeteo())
        assertEquals("Australia/Brisbane", f.timezone)
        val n = f.now!!
        assertEquals(31.4, n.tempC!!, 0.01)
        assertEquals(24.14, n.visibilityKm!!, 0.01)
        assertEquals("ESE", n.windPoint)
        assertEquals(Condition.PARTLY_CLOUDY, n.code)
        assertEquals(48, f.hours.size)
        assertEquals(14, f.days.size)
        assertEquals(8, f.nextHour.size)
        assertEquals(Condition.STORM, f.hours[0].code)
        assertEquals("Models", f.days[0].source)
    }

    @Test fun missingPartsAreNull() {
        val f = OpenMeteo.parseForecast("""{"current":{"temperature_2m":null},"hourly":{"time":[1],"temperature_2m":[null]}}""")
        assertNull(f.now!!.tempC)
        assertNull(f.hours[0].tempC)
        assertEquals(0, f.days.size)
    }

    @Test fun urls() {
        val pub = OpenMeteo.Endpoint(OpenMeteo.PUBLIC, OpenMeteo.PUBLIC_AIR, null)
        val u = OpenMeteo.forecastUrl(pub, -19.3123456, 146.7, "bom_access_global")
        assertTrue(u.startsWith("https://api.open-meteo.com/v1/forecast?latitude=-19.3123&longitude=146.7000"))
        assertTrue(u.contains("models=bom_access_global"))
        assertTrue(!u.contains("apikey"))
        assertTrue(!OpenMeteo.forecastUrl(pub, 0.1, 0.1, "best_match").contains("models="))
        val paid = OpenMeteo.Endpoint(OpenMeteo.PAID, OpenMeteo.PAID_AIR, "a b")
        assertTrue(OpenMeteo.forecastUrl(paid, 1.0, 1.0, "").endsWith("&apikey=a+b"))
    }

    @Test fun search() {
        val p = OpenMeteo.parseSearch("""{"results":[{"id":2146142,"name":"Townsville","latitude":-19.26,"longitude":146.81,"admin1":"Queensland","country":"Australia","timezone":"Australia/Brisbane"}]}""")
        assertEquals("Townsville", p[0].name)
        assertEquals("Queensland, Australia", p[0].area)
        assertEquals("om-2146142", p[0].id)
        assertEquals(0, OpenMeteo.parseSearch("""{"generationtime_ms":0.2}""").size)
    }

    @Test fun air() {
        val a = OpenMeteo.parseAir("""{"current":{"us_aqi":22,"pm2_5":6.1,"grass_pollen":null,"birch_pollen":2.0,"alder_pollen":1.0}}""")!!
        assertEquals(22, a.index)
        assertNull(a.pollenGrass)
        assertEquals(3.0, a.pollenTree!!, 0.01)
    }
}

class CombineTest {
    private val place = Place("p", "Bohle Plains", "QLD", -19.31, 146.73, geohash = "rk864uf", timezone = "Australia/Brisbane")

    @Test fun bomForTheForecastModelsForTheRest() {
        val obs = """{"metadata":{"issue_time":"2026-12-05T03:51:00Z"},"data":{"temp":30.1,"humidity":60,"wind":{"speed_kilometre":24,"direction":"ESE"},"station":{"name":"Townsville"}}}"""
        val raw = WeatherRepo.Raw(bomObs = obs, bomDaily = Samples.bomDaily(), om = Samples.openMeteo(), fetchedAt = 1)
        val w = WeatherRepo.combine(place, raw, bomForecast = true, bomNow = true)
        // BOM's station for temperature, the models for pressure and visibility
        assertEquals(30.1, w.now!!.tempC!!, 0.01)
        assertEquals(1008.2, w.now!!.pressureHpa!!, 0.01)
        assertNotNull(w.now!!.visibilityKm)
        // 7 BOM days, then model days after
        assertEquals("BOM", w.days.first().source)
        assertEquals(7, w.days.count { it.source == "BOM" })
        assertTrue(w.days.any { it.source == "Models" })
        assertTrue(w.days.size in 13..14)
        // BOM's missing low for today is filled from the models
        assertEquals(23.0, w.days.first().minC!!, 0.01)
        assertEquals("Hot and humid. Storms likely.", w.days.first().text)
        // days are in order and not doubled up
        assertEquals(w.days.map { it.date }.sorted(), w.days.map { it.date })
        assertEquals(w.days.size, w.days.map { it.date }.toSet().size)
        assertTrue(w.hours.isNotEmpty())
        assertTrue(w.credits.any { it.contains("BOM") })
    }

    @Test fun modelsOnlyWhenBomIsOff() {
        val raw = WeatherRepo.Raw(bomDaily = Samples.bomDaily(), om = Samples.openMeteo(), fetchedAt = 1)
        val w = WeatherRepo.combine(place, raw, bomForecast = false, bomNow = false)
        assertTrue(w.days.all { it.source == "Models" })
        assertEquals(31.4, w.now!!.tempC!!, 0.01)
    }

    @Test fun nothingFetchedYet() {
        val w = WeatherRepo.combine(place, WeatherRepo.Raw(), bomForecast = true, bomNow = true)
        assertNull(w.now)
        assertTrue(w.days.isEmpty())
        assertTrue(w.hours.isEmpty())
    }

    @Test fun brokenAnswersDontCrash() {
        val w = WeatherRepo.combine(place, WeatherRepo.Raw(bomObs = "<html>", bomDaily = "{", om = "[]", air = "nope"), bomForecast = true, bomNow = true)
        assertNull(w.now)
        assertNull(w.air)
    }
}

class MapLinksTest {
    private fun near(expected: Pair<Double, Double>, got: Pair<Double, Double>?, within: Double = 0.001) {
        assertNotNull("no place found", got)
        assertEquals(expected.first, got!!.first, within)
        assertEquals(expected.second, got.second, within)
    }

    @Test fun coordinates() {
        near(-19.31 to 146.73, MapLinks.parse("-19.31, 146.73"))
        near(-19.31 to 146.73, MapLinks.parse("-19.31 146.73"))
        near(-19.31 to 146.73, MapLinks.parse("19.31 S, 146.73 E"))
        near(-19.31 to 146.73, MapLinks.parse("19.31°S 146.73°E"))
        near(51.5 to -0.12, MapLinks.parse("51.5 N 0.12 W"))
        assertNull(MapLinks.parse("Bohle Plains"))
        assertNull(MapLinks.parse("0, 0"))
        assertNull(MapLinks.parse("123, 456"))
    }

    @Test fun geoLinks() {
        near(-19.31 to 146.73, MapLinks.parse("geo:-19.31,146.73?z=12"))
        near(-19.31 to 146.73, MapLinks.parse("geo:0,0?q=-19.31,146.73(Home)"))
        near(-19.31 to 146.73, MapLinks.parse("geo:0,0?q=-19.31%2C146.73(Bohle+Plains)"))
        assertEquals("Home", MapLinks.label("geo:0,0?q=-19.31,146.73(Home)"))
    }

    @Test fun google() {
        near(-27.47 to 153.02, MapLinks.parse("https://www.google.com/maps/place/Brisbane/@-27.47,153.02,12z"))
        // the pin's own point wins over where the map was looking
        near(-27.4698 to 153.0251, MapLinks.parse("https://www.google.com/maps/place/Brisbane/@-27.3,152.9,10z/data=!3m1!4b1!4m6!3m5!1s0x0:0x0!8m2!3d-27.4698!4d153.0251"))
        near(-33.8688 to 151.2093, MapLinks.parse("https://maps.google.com/?q=-33.8688,151.2093"))
        near(-33.8688 to 151.2093, MapLinks.parse("https://www.google.com/maps/search/?api=1&query=-33.8688%2C151.2093"))
        near(-33.8688 to 151.2093, MapLinks.parse("https://www.google.com/maps/dir//-33.8688,151.2093"))
        near(-33.8688 to 151.2093, MapLinks.parse("https://www.google.com/maps/search/-33.8688,+151.2093"))
    }

    @Test fun apple() {
        near(-19.31 to 146.73, MapLinks.parse("https://maps.apple.com/?ll=-19.31,146.73&q=Dropped%20Pin"))
        near(-19.31 to 146.73, MapLinks.parse("https://maps.apple.com/place?coordinate=-19.31,146.73&name=Home"))
        near(-19.31 to 146.73, MapLinks.parse("https://maps.apple.com/?address=Bohle%20Plains&sll=-19.31,146.73"))
        near(-19.31 to 146.73, MapLinks.parse("http://maps.apple.com/?daddr=-19.31,146.73"))
    }

    @Test fun openStreetMap() {
        near(-27.4698 to 153.0251, MapLinks.parse("https://www.openstreetmap.org/#map=12/-27.4698/153.0251"))
        near(-19.31 to 146.73, MapLinks.parse("https://www.openstreetmap.org/?mlat=-19.31&mlon=146.73#map=15/-19.31/146.73"))
        // short links carry the spot in the code (to about the zoom's accuracy)
        near(-19.31 to 146.73, MapLinks.parse("https://osm.org/go/vJBiaz0D"), within = 0.01)
        near(-27.4698 to 153.0251, MapLinks.parse("https://osm.org/go/ueD2VmL?m="), within = 0.05)
    }

    @Test fun otherApps() {
        // Waze
        near(-19.31 to 146.73, MapLinks.parse("https://waze.com/ul?ll=-19.31%2C146.73&navigate=yes"))
        near(-19.31 to 146.73, MapLinks.parse("https://www.waze.com/live-map/directions?to=ll.-19.31%2C146.73"))
        near(-19.31 to 146.73, MapLinks.parse("https://waze.com/ul/hrk864utx0"), within = 0.001)
        // Bing, HERE, OsmAnd
        near(-19.31 to 146.73, MapLinks.parse("https://www.bing.com/maps?cp=-19.31~146.73&lvl=11"))
        near(-19.31 to 146.73, MapLinks.parse("https://share.here.com/l/-19.31,146.73,Home"))
        near(-19.31 to 146.73, MapLinks.parse("https://wego.here.com/?map=-19.31,146.73,15,normal"))
        near(-19.31 to 146.73, MapLinks.parse("https://osmand.net/map?pin=-19.31,146.73#15/-19.31/146.73"))
        near(-19.31 to 146.73, MapLinks.parse("https://osmand.net/go.html?lat=-19.31&lon=146.73&z=15"))
        // Organic Maps and CoMaps
        near(-19.31 to 146.73, MapLinks.parse("ge0://ofGCRlz4Dx/Home"), within = 0.001)
        near(-33.8688 to 151.2093, MapLinks.parse("https://omaps.app/odO_iNNuqB/Sydney"), within = 0.001)
        near(-33.8688 to 151.2093, MapLinks.parse("Sydney https://comaps.at/odO_iNNuqB/Sydney"), within = 0.001)
    }

    @Test fun shortLinksNeedALook() {
        assertEquals("Google", MapLinks.needsLookup("https://maps.app.goo.gl/AbCdEf123"))
        assertEquals("Google", MapLinks.needsLookup("Bohle Plains\nhttps://maps.app.goo.gl/AbCdEf123"))
        assertEquals("Apple", MapLinks.needsLookup("https://maps.apple/p/AbCdEf"))
        assertNull(MapLinks.needsLookup("https://maps.apple.com/?ll=-19.31,146.73"))
        assertNull(MapLinks.needsLookup("hello"))
        assertEquals("https://maps.app.goo.gl/AbCdEf123", MapLinks.firstLink("Bohle Plains https://maps.app.goo.gl/AbCdEf123"))
        assertEquals("Bohle Plains", MapLinks.label("Bohle Plains\nhttps://maps.app.goo.gl/AbCdEf123"))
        assertEquals("Palm Island", MapLinks.label("https://www.google.com/maps/place/Palm+Island/@-18.73,146.58,13z"))
        assertEquals("Charters Towers", MapLinks.label("https://maps.apple.com/?ll=-20.07,146.26&q=Charters%20Towers"))
        assertNull(MapLinks.label("https://maps.apple.com/?ll=-19.31,146.73&q=Dropped%20Pin"))
        assertNull(MapLinks.label("https://maps.apple.com/?q=-19.31,146.73"))
    }

    @Test fun pages() {
        near(-19.31 to 146.73, MapLinks.fromPage("""<meta property="place:location:latitude" content="-19.31"><meta property="place:location:longitude" content="146.73">"""))
        near(-19.31 to 146.73, MapLinks.fromPage("""<a href="https://maps.google.com/maps/api/staticmap?center=-19.31%2C146.73&amp;zoom=15">"""))
        assertNull(MapLinks.fromPage("""<script>var a = foo@2,3;</script>"""))
    }
}

class RadarFeedTest {
    private val radars = RadarFeed.parse(java.io.File("src/main/assets/bom_radars.tsv").readText())

    @Test fun radarsFromBom() {
        assertTrue(radars.size > 50)
        val tsv = radars.first { it.id == "106" }
        assertEquals("Townsville", tsv.name)
        assertEquals(listOf(64, 128, 256, 512), tsv.views.map { it.km })
        assertEquals("IDR1063", tsv.product(3))
        // the old Hervey Range radar is gone (BOM has no pictures from it)
        assertTrue(radars.none { it.id == "73" })
        val cairns = radars.first { it.id == "19" }
        assertEquals("IDR193", cairns.product(3))
    }

    @Test fun framesFromAListing() {
        val now = java.time.ZonedDateTime.of(2026, 12, 5, 13, 52, 0, 0, ZoneOffset.UTC).toInstant().toEpochMilli()
        val stamp = java.time.format.DateTimeFormatter.ofPattern("yyyyMMddHHmm")
        val start = java.time.ZonedDateTime.of(2026, 12, 5, 11, 54, 0, 0, ZoneOffset.UTC)
        // two hours of pictures every 5 minutes, newest 13:49, plus other views and other files
        val names = (0..23).map { i -> "IDR1063.T." + start.plusMinutes(5L * i).format(stamp) + ".png" } +
            listOf("IDR1064.T.202612051349.png", "IDR1063.gif", "junk")
        val f = RadarFeed.frames(names, "IDR1063", now)
        assertEquals(12, f.size)
        assertEquals("IDR1063.T.202612051349.png", f.last().name)
        assertTrue(f.all { it.name.startsWith("IDR1063.T.") })
        assertTrue(f.zipWithNext().all { (a, b) -> a.at < b.at })
        // nothing in the last hour: the newest there is, so the screen isn't empty
        assertEquals(1, RadarFeed.frames(names, "IDR1063", now + 24 * 3600_000L).size)
        assertTrue(RadarFeed.frames(names, "IDR999", now).isEmpty())
    }

    @Test fun whereAPlaceIsOnThePicture() {
        val tsv = radars.first { it.id == "106" }
        val v = tsv.view(128)!!
        // the radar itself is in the middle
        val mid = RadarFeed.position(tsv, v, tsv.lat, tsv.lon)!!
        assertEquals(0.5, mid.first, 0.01)
        assertEquals(0.5, mid.second, 0.01)
        // Bohle Plains is a little north (up) and east (right) of the radar
        val home = RadarFeed.position(tsv, v, -19.31, 146.69)!!
        assertTrue(home.first > 0.5 && home.first < 0.6)
        assertTrue(home.second < 0.5 && home.second > 0.4)
        // Brisbane is far off the 128 km picture
        assertNull(RadarFeed.position(tsv, v, -27.47, 153.02))
        // the corners are the corners
        val tl = RadarFeed.position(tsv, v, v.corners[1].first, v.corners[1].second)!!
        assertEquals(0.0, tl.first, 0.01)
        assertEquals(0.0, tl.second, 0.01)
    }

    @Test fun pictureTimes() {
        assertEquals(java.time.ZonedDateTime.of(2026, 12, 5, 13, 49, 0, 0, ZoneOffset.UTC).toInstant().toEpochMilli(), RadarFeed.timeOf("IDR1063.T.202612051349.png"))
        assertNull(RadarFeed.timeOf("IDR1063.background.png"))
    }
}

class NetTest {
    @Test fun reasonsInPlainWords() {
        assertTrue(Net.why(Net.HttpError(403, "x")).contains("403"))
        assertTrue(Net.why(java.net.UnknownHostException()).contains("internet"))
        assertTrue(Net.why(java.net.SocketTimeoutException()).contains("too long"))
    }
}

class WordsTest {
    @Test fun categories() {
        assertEquals("Extreme", Words.uv(11.2))
        assertEquals("Low", Words.uv(1.0))
        assertEquals("Good", Words.air(22))
        assertEquals("Hazardous", Words.air(400))
    }

    @Test fun moon() {
        // a known full moon: 2026-12-24 01:28 UTC
        val age = Words.moonAge(Instant.parse("2026-12-24T01:28:00Z").toEpochMilli())
        assertEquals("Full moon", Words.moonName(age))
        assertTrue(Words.moonLit(age) > 95)
    }
}
