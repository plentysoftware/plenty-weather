package org.plentysoftware.weather

import okhttp3.Call
import okhttp3.OkHttpClient
import okhttp3.Request
import java.io.ByteArrayOutputStream
import java.io.IOException
import java.util.concurrent.TimeUnit

/**
 * Plain HTTPS fetching, straight from the phone to each weather service (nothing goes through a Plenty server).
 * Only https addresses are allowed, answers are size-capped, and nothing identifying is sent: no account, no id,
 * just the place asked about.
 *
 * 0.2.0: OkHttp instead of Android's own connection. Android's tries each of a service's addresses one after
 * another and waits the whole timeout on each, so a home network with broken IPv6 (or one slow address) could
 * hold a single request up for minutes. OkHttp tries IPv6 and IPv4 side by side and uses whichever answers first,
 * and every request has a hard limit on its total time ([CALL_SECONDS]), whatever happens along the way.
 */
object Net {
    /** Big enough for 14 days of hourly data; anything bigger isn't a weather answer. */
    private const val MAX_BYTES = 4 * 1024 * 1024
    const val CONNECT_SECONDS = 6L
    const val CALL_SECONDS = 15L

    var userAgent = "PlentyWeather/1 (+https://apps.plentysoftware.org/weather/)"

    class HttpError(val code: Int, message: String) : IOException(message)

    /** One client for the whole app: connections are reused, so the second request to a service is quick. */
    val client: OkHttpClient by lazy {
        OkHttpClient.Builder()
            .connectTimeout(CONNECT_SECONDS, TimeUnit.SECONDS)
            .readTimeout(12, TimeUnit.SECONDS)
            .callTimeout(CALL_SECONDS, TimeUnit.SECONDS)
            .fastFallback(true)
            .retryOnConnectionFailure(true)
            .followRedirects(true)
            .followSslRedirects(false)
            .build()
    }

    fun get(url: String, headers: Map<String, String> = emptyMap(), callSeconds: Long = CALL_SECONDS): String =
        bytes(url, headers, "application/json", callSeconds).toString(Charsets.UTF_8)

    fun bytes(url: String, headers: Map<String, String> = emptyMap(), accept: String = "*/*", callSeconds: Long = CALL_SECONDS): ByteArray {
        require(url.startsWith("https://")) { "Only secure (https) addresses are used" }
        val req = Request.Builder().url(url)
            .header("User-Agent", userAgent)
            .header("Accept", accept)
            .apply { headers.forEach { (k, v) -> header(k, v) } }
            .build()
        val call: Call = client.newCall(req)
        if (callSeconds != CALL_SECONDS) call.timeout().timeout(callSeconds, TimeUnit.SECONDS)
        call.execute().use { res ->
            // a redirect must not leave https
            if (!res.request.url.isHttps) throw IOException("The weather service sent us somewhere insecure")
            if (!res.isSuccessful) throw HttpError(res.code, "The weather service answered ${res.code}")
            val body = res.body
            if (body.contentLength() > MAX_BYTES) throw IOException("The weather service sent far too much")
            val out = ByteArrayOutputStream()
            body.byteStream().use { input ->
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
    }

    fun enc(s: String): String = java.net.URLEncoder.encode(s, "UTF-8")

    /** A plain-words reason for a failed request, for the screen and the connection check. */
    fun why(e: Throwable?): String = when (e) {
        null -> "Unknown problem"
        is HttpError -> when (e.code) {
            403 -> "Refused (403): the service blocked this request"
            404 -> "Not found (404)"
            429 -> "Too many requests (429): try again in a minute"
            in 500..599 -> "The service is having trouble (${e.code})"
            else -> "Answered ${e.code}"
        }
        is java.net.UnknownHostException -> "No internet, or the service's name couldn't be looked up"
        is java.net.SocketTimeoutException, is java.io.InterruptedIOException -> "Took too long (no answer in ${CALL_SECONDS} seconds)"
        is javax.net.ssl.SSLException -> "Secure connection failed"
        is java.net.ConnectException -> "Couldn't connect"
        else -> e.message?.take(120) ?: e.javaClass.simpleName
    }
}
