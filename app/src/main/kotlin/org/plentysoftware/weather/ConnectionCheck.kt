package org.plentysoftware.weather

import android.app.Activity
import android.content.ClipData
import android.content.ClipboardManager
import android.content.Context
import android.os.Build
import android.view.Gravity
import android.view.View
import android.view.ViewGroup
import android.widget.LinearLayout
import android.widget.ScrollView
import androidx.appcompat.app.AlertDialog
import org.fossify.commons.extensions.getProperTextColor
import org.fossify.commons.extensions.toast
import org.plentysoftware.theme.PlentyTheme
import org.plentysoftware.ui.PlentyUi
import org.plentysoftware.ui.showPlenty

/**
 * Connection check (0.2.0): asks each service Weather uses, one by one, and shows how long each took and what went
 * wrong in plain words, so a slow or missing forecast can be pinned down (your network, or the service). The results
 * can be copied for a bug report. Nothing is sent anywhere by the check itself except the same requests the app makes
 * for your place.
 */
object ConnectionCheck {
    private class Test(val name: String, val what: String, val run: (Context) -> String?)

    private fun tests(place: Place?): List<Test> {
        val lat = place?.lat ?: -19.31
        val lon = place?.lon ?: 146.73
        val gh = place?.geohash ?: Geo.geohash(lat, lon, 6)
        return listOf(
            Test("Internet", "Can this phone reach the internet at all") { _ ->
                Net.bytes("https://api.open-meteo.com/v1/forecast?latitude=0&longitude=0&current=temperature_2m", callSeconds = 10); null
            },
            Test("BOM forecasts", "The Bureau of Meteorology's forecast service") { _ -> Net.get("https://api.weather.bom.gov.au/v1/locations/${gh.take(6)}/forecasts/daily"); null },
            Test("BOM place lookup", "Finding BOM's place for a point") { _ -> Bom.nearestOrThrow(lat, lon) ?: return@Test "BOM didn't know this place"; null },
            Test("Open-Meteo", "Hourly detail, 14 days, and the forecast outside Australia") { c ->
                val e = WeatherPrefs(c).openMeteo()
                Net.get(OpenMeteo.forecastUrl(e, lat, lon, WeatherPrefs(c).model)); null
            },
            Test("Air quality", "Open-Meteo's air quality and pollen") { c -> Net.get(OpenMeteo.airUrl(WeatherPrefs(c).openMeteo(), lat, lon)); null },
            Test("BOM radar pictures", "BOM's radar server (ftp.bom.gov.au)") { c ->
                val r = place?.let { RadarFeed.forPlace(c, it) } ?: RadarFeed.nearest(c, lat, lon, 1).firstOrNull()?.first ?: return@Test "No BOM radar near here"
                BomFtp.open().use { ftp ->
                    ftp.cd(BomFtp.RADAR_DIR)
                    val n = ftp.list("${r.product(r.views.first().res)}.T.*").size
                    if (n == 0) "Reached, but ${r.name} has no pictures just now" else null
                }
            },
            Test("Your location", "Whether Weather can use the phone's location") { c ->
                when {
                    !Here.allowed(c) -> "Not allowed (only needed for My location)"
                    !Here.locationOn(c) -> "Location is turned off on this phone"
                    else -> null
                }
            },
        )
    }

    fun show(activity: Activity, place: Place?) {
        if (activity.isFinishing || activity.isDestroyed) return
        val text = activity.getProperTextColor()
        val card = PlentyUi.cardColor(activity)
        val muted = PlentyTheme.mix(text, card, 0.4f)
        val dp = { v: Int -> PlentyUi.dp(activity, v) }
        val list = LinearLayout(activity).apply { orientation = LinearLayout.VERTICAL; setPadding(dp(22), dp(4), dp(22), dp(4)) }
        list.addView(PlentyUi.text(activity, activity.getString(R.string.w_check_intro, place?.name ?: "Townsville"), 0.9f, muted).apply { setPadding(0, 0, 0, dp(10)) })
        val all = tests(place)
        val results = arrayOfNulls<String>(all.size)
        val rows = all.map { t ->
            val row = LinearLayout(activity).apply { orientation = LinearLayout.HORIZONTAL; gravity = Gravity.CENTER_VERTICAL; setPadding(0, dp(6), 0, dp(6)) }
            val mark = PlentyUi.text(activity, "…", 1.1f, muted, bold = true).apply { gravity = Gravity.CENTER }
            row.addView(mark, LinearLayout.LayoutParams(dp(28), ViewGroup.LayoutParams.WRAP_CONTENT))
            val words = LinearLayout(activity).apply { orientation = LinearLayout.VERTICAL }
            words.addView(PlentyUi.text(activity, t.name, 0.98f, text, bold = true))
            val detail = PlentyUi.text(activity, t.what, 0.82f, muted)
            words.addView(detail)
            row.addView(words, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
            list.addView(row)
            Triple(row, mark, detail)
        }
        val summary = PlentyUi.text(activity, "", 0.88f, text).apply { setPadding(0, dp(10), 0, 0); visibility = View.GONE }
        list.addView(summary)
        val dialog = AlertDialog.Builder(activity)
            .setTitle(R.string.w_connection_check)
            .setView(ScrollView(activity).apply { addView(list) })
            .setPositiveButton(R.string.w_done, null)
            .setNeutralButton(R.string.w_copy_results, null)
            .showPlenty(activity)
        dialog.getButton(AlertDialog.BUTTON_NEUTRAL)?.setOnClickListener {
            val report = buildString {
                append("Plenty Weather ${BuildConfig.VERSION_NAME} connection check, Android ${Build.VERSION.RELEASE}\n")
                all.forEachIndexed { i, t -> append("${t.name}: ${results[i] ?: "not finished"}\n") }
                WeatherRepo.lastAttempts.takeIf { it.isNotEmpty() }?.let { a ->
                    append("Last weather fetch:\n")
                    a.forEach { append("  ${it.what}: ${if (it.ok) "ok" else it.why} (${it.ms} ms)\n") }
                }
            }
            (activity.getSystemService(Context.CLIPBOARD_SERVICE) as? ClipboardManager)?.setPrimaryClip(ClipData.newPlainText("Connection check", report))
            activity.toast(R.string.w_copied)
        }
        Thread {
            var slow = 0
            var failed = 0
            all.forEachIndexed { i, t ->
                val start = System.currentTimeMillis()
                val problem = try {
                    t.run(activity)
                } catch (e: Throwable) {
                    Net.why(e)
                }
                val ms = System.currentTimeMillis() - start
                if (problem != null) failed++ else if (ms > 4000) slow++
                results[i] = if (problem == null) "ok (${ms} ms)" else "$problem (${ms} ms)"
                activity.runOnUiThread {
                    val (row, mark, detail) = rows[i]
                    val good = problem == null
                    mark.text = if (good && ms <= 4000) "✓" else if (good) "!" else "✕"
                    mark.setTextColor(if (good && ms <= 4000) PlentyTheme.textAccent(activity) else if (good) 0xFFB26A00.toInt() else 0xFFC62828.toInt())
                    detail.text = if (good) "${seconds(ms)}${if (ms > 4000) " · slow" else ""}" else "$problem · ${seconds(ms)}"
                    row.contentDescription = "${t.name}: ${detail.text}"
                }
            }
            activity.runOnUiThread {
                summary.visibility = View.VISIBLE
                summary.text = activity.getString(
                    when {
                        failed > 0 -> R.string.w_check_some_failed
                        slow > 0 -> R.string.w_check_slow
                        else -> R.string.w_check_all_good
                    },
                )
            }
        }.apply { isDaemon = true; name = "connection-check" }.start()
    }

    private fun seconds(ms: Long) = if (ms < 1000) "$ms ms" else String.format(java.util.Locale.getDefault(), "%.1f s", ms / 1000.0)
}
