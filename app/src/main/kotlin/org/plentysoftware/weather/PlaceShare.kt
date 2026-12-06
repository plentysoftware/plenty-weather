package org.plentysoftware.weather

import android.app.Activity
import java.util.Locale

/**
 * Share with someone (0.20.0): one of your places, to anyone. Shows it as a QR code (a geo: link, which any phone's
 * camera opens in a map app or in Plenty Weather), and "Send another way" offers Android's share sheet (Bluetooth,
 * Quick Share, a message) with the name, the geo: link and an OpenStreetMap link. Nothing goes through any server,
 * and the weather itself isn't sent: their phone asks for it.
 */
object PlaceShare {
    fun send(activity: Activity, place: Place) {
        org.plentysoftware.share.SendOnce(activity, place.name, geo(place), shareText = text(place))
    }

    /** "geo:-19.31000,146.69000?q=-19.31000,146.69000(Bohle Plains)": the spot with its name, read by every map app. */
    fun geo(place: Place): String {
        val at = "${f(place.lat)},${f(place.lon)}"
        return "geo:$at?q=$at(${java.net.URLEncoder.encode(place.name.replace("(", "").replace(")", ""), "UTF-8").replace("+", "%20")})"
    }

    /** What the share sheet sends: the name, where it is, a geo: link and an OpenStreetMap link anyone can open. */
    fun text(place: Place): String = listOf(
        place.name + if (place.area.isNotBlank()) ", ${place.area}" else "",
        geo(place),
        "https://www.openstreetmap.org/?mlat=${f(place.lat)}&mlon=${f(place.lon)}#map=12/${f(place.lat)}/${f(place.lon)}",
    ).joinToString("\n")

    private fun f(v: Double) = String.format(Locale.ROOT, "%.5f", v)
}
