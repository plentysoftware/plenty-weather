package org.plentysoftware.weather

import java.io.ByteArrayOutputStream
import java.io.IOException
import java.net.HttpURLConnection
import java.net.URL

/**
 * Plain HTTPS fetching, straight from the phone to each weather service (nothing goes through a Plenty server).
 * Only https addresses are allowed, answers are size-capped, and nothing identifying is sent: no account, no id,
 * just the place asked about.
 */
object Net {
    /** Big enough for 14 days of hourly data; anything bigger isn't a weather answer. */
    private const val MAX_BYTES = 4 * 1024 * 1024
    var userAgent = "PlentyWeather/1 (+https://apps.plentysoftware.org/weather/)"

    class HttpError(val code: Int, message: String) : IOException(message)

    fun get(url: String, headers: Map<String, String> = emptyMap()): String {
        require(url.startsWith("https://")) { "Only secure (https) addresses are used" }
        val c = URL(url).openConnection() as HttpURLConnection
        try {
            c.connectTimeout = 12_000
            c.readTimeout = 20_000
            c.instanceFollowRedirects = true
            c.setRequestProperty("User-Agent", userAgent)
            c.setRequestProperty("Accept", "application/json")
            headers.forEach { (k, v) -> c.setRequestProperty(k, v) }
            val code = c.responseCode
            if (code !in 200..299) throw HttpError(code, "The weather service answered $code")
            // a redirect must not leave https
            if (c.url.protocol != "https") throw IOException("The weather service sent us somewhere insecure")
            return read(c).toString(Charsets.UTF_8)
        } finally {
            c.disconnect()
        }
    }

    private fun read(c: HttpURLConnection): ByteArray {
        val out = ByteArrayOutputStream()
        c.inputStream.use { input ->
            val buf = ByteArray(16 * 1024)
            while (true) {
                val n = input.read(buf)
                if (n < 0) break
                out.write(buf, 0, n)
                if (out.size() > MAX_BYTES) throw IOException("The weather service sent far too much")
            }
        }
        return out.toByteArray()
    }

    fun enc(s: String): String = java.net.URLEncoder.encode(s, "UTF-8")
}
