package org.plentysoftware.weather

import android.app.Activity
import android.view.Gravity
import android.view.ViewGroup
import android.widget.LinearLayout
import android.widget.ProgressBar
import android.widget.TextView
import androidx.appcompat.app.AlertDialog
import org.fossify.commons.extensions.getProperTextColor
import org.fossify.commons.extensions.toast
import org.plentysoftware.theme.PlentyTheme
import org.plentysoftware.ui.PlentyChoice
import org.plentysoftware.ui.PlentyDialogs
import org.plentysoftware.ui.PlentyUi
import org.plentysoftware.ui.choose
import org.plentysoftware.ui.PlentyAlertBuilder

/**
 * Adding a place, the same way from everywhere (0.2.0): My location with a progress window that says what it's doing,
 * a pasted or shared link from any map app ([MapLinks]), and short links, which need a look online and are only
 * opened after you say yes.
 */
object PlaceAdder {
    /** A small window with a progress bar and a line saying what's happening; Cancel stops waiting. */
    class Progress(private val activity: Activity, title: String, onCancel: () -> Unit) {
        private val line: TextView
        private val bar: ProgressBar
        private val dialog: AlertDialog
        var cancelled = false
            private set

        init {
            val dp = { v: Int -> PlentyUi.dp(activity, v) }
            val box = LinearLayout(activity).apply { orientation = LinearLayout.VERTICAL; setPadding(dp(24), dp(8), dp(24), dp(4)) }
            line = PlentyUi.text(activity, "", 0.95f, activity.getProperTextColor())
            bar = ProgressBar(activity, null, android.R.attr.progressBarStyleHorizontal).apply {
                isIndeterminate = true
                progressTintList = android.content.res.ColorStateList.valueOf(PlentyTheme.buttonColor(activity))
                indeterminateTintList = progressTintList
            }
            box.addView(line)
            box.addView(bar, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT).apply { topMargin = dp(12) })
            dialog = PlentyAlertBuilder(activity).setTitle(title).setView(box).setCancelable(false)
                .setNegativeButton(android.R.string.cancel) { _, _ -> cancelled = true; onCancel() }
                .show()
        }

        /** Step [step] of [of]: [words]. */
        fun step(words: String, step: Int, of: Int) {
            if (cancelled) return
            line.text = activity.getString(R.string.w_step_of, step, of, words)
            bar.isIndeterminate = false
            bar.max = of * 10
            bar.progress = (step - 1) * 10 + 3
            line.announceForAccessibility(words)
        }

        fun close() = runCatching { dialog.dismiss() }
    }

    /**
     * My location: finds the phone (a recent position straight away, else every location source at once), then
     * BOM's place for it, then adds it. [added] runs with the place on the main thread.
     */
    fun myLocation(activity: Activity, added: (Place) -> Unit) {
        if (!Here.locationOn(activity)) {
            PlentyDialogs.show(activity, activity.getString(R.string.w_location_off_title), activity.getString(R.string.w_location_off), activity.getString(R.string.w_open_location_settings), {
                runCatching { activity.startActivity(android.content.Intent(android.provider.Settings.ACTION_LOCATION_SOURCE_SETTINGS)) }
            }, activity.getString(android.R.string.cancel))
            return
        }
        val progress = Progress(activity, activity.getString(R.string.w_use_my_location)) {}
        progress.step(activity.getString(R.string.w_finding), 1, 3)
        Here.find(activity) { loc ->
            if (progress.cancelled || activity.isFinishing) return@find
            if (loc == null) {
                progress.close()
                activity.toast(R.string.w_location_failed)
                return@find
            }
            progress.step(activity.getString(R.string.w_naming), 2, 3)
            Thread {
                // the name and BOM's place, or "My location" if BOM is slow (it's named properly on the next open)
                val named = timed(6_000) { Here.named(activity, loc.latitude, loc.longitude) }
                activity.runOnUiThread {
                    if (progress.cancelled || activity.isFinishing) return@runOnUiThread
                    progress.step(activity.getString(R.string.w_adding), 3, 3)
                    val p = Places.add(
                        activity,
                        Place(
                            Places.MINE, named?.first ?: activity.getString(R.string.w_my_location), named?.second ?: "",
                            loc.latitude, loc.longitude, mine = true, geohash = named?.third,
                        ),
                    )
                    progress.close()
                    added(p)
                }
            }.apply { isDaemon = true }.start()
        }
    }

    /** Runs [work], but gives up waiting after [ms] (null then). */
    fun <T> timed(ms: Long, work: () -> T?): T? {
        val f = java.util.concurrent.FutureTask(work)
        Thread(f).apply { isDaemon = true }.start()
        return try {
            f.get(ms, java.util.concurrent.TimeUnit.MILLISECONDS)
        } catch (_: Exception) {
            null
        }
    }

    /**
     * A place from text (pasted, or shared from another app). Coordinates and most links are read straight away;
     * a short link asks first ([confirmLookup]). [added] runs with the place; [none] if there's no place in it.
     */
    fun fromText(activity: Activity, text: String, added: (Place) -> Unit, none: () -> Unit = { activity.toast(R.string.w_paste_none) }) {
        val point = MapLinks.parse(text)
        if (point != null) {
            name(activity, point, MapLinks.label(text), added)
            return
        }
        val owner = MapLinks.needsLookup(text)
        val link = MapLinks.firstLink(text)
        if (owner == null || link == null) return none()
        confirmLookup(activity, owner, link, text, added)
    }

    /**
     * Short links hide the spot: say so, and open the link only if the person says yes. (Their map app already
     * knows the spot; this is one request to the link's owner to see where it points.)
     */
    private fun confirmLookup(activity: Activity, owner: String, link: String, text: String, added: (Place) -> Unit) {
        PlentyDialogs.choose(
            activity, activity.getString(R.string.w_lookup_title), activity.getString(R.string.w_lookup_text, owner),
            listOf(
                PlentyChoice(activity.getString(R.string.w_lookup_yes), activity.getString(R.string.w_lookup_yes_info, owner)) {
                    val progress = Progress(activity, activity.getString(R.string.w_lookup_title)) {}
                    progress.step(activity.getString(R.string.w_lookup_opening, owner), 1, 2)
                    Thread {
                        val point = runCatching { MapLinks.lookUp(link) }.getOrNull()
                        activity.runOnUiThread {
                            if (progress.cancelled || activity.isFinishing) return@runOnUiThread
                            progress.close()
                            if (point == null) {
                                PlentyDialogs.show(activity, activity.getString(R.string.w_lookup_failed_title), activity.getString(R.string.w_lookup_failed), activity.getString(R.string.w_ok), {})
                            } else name(activity, point, MapLinks.label(text), added)
                        }
                    }.apply { isDaemon = true }.start()
                },
                PlentyChoice(activity.getString(R.string.w_lookup_other), activity.getString(R.string.w_lookup_other_info)) {
                    paste(activity, added)
                },
            ),
        )
    }

    /** Names a point (BOM's place, or the phone's geocoder, or its coordinates) and adds it. */
    private fun name(activity: Activity, point: Pair<Double, Double>, label: String?, added: (Place) -> Unit) {
        val (lat, lon) = point
        val progress = Progress(activity, activity.getString(R.string.w_add_place)) {}
        progress.step(activity.getString(R.string.w_naming), 1, 2)
        Thread {
            val named = timed(6_000) { Here.named(activity, lat, lon) }
            activity.runOnUiThread {
                if (progress.cancelled || activity.isFinishing) return@runOnUiThread
                progress.close()
                val name = label ?: named?.first ?: Geo.describe(lat, lon)
                // under a name from the link: the place it's in, unless that's the same name again
                val area = if (label != null && !named?.first.equals(label, ignoreCase = true)) named?.first.orEmpty() else named?.second.orEmpty()
                val p = Places.add(activity, Place("", name, area, lat, lon, geohash = named?.third))
                added(p)
            }
        }.apply { isDaemon = true }.start()
    }

    /** "Enter coordinates or paste a map link", with the clipboard's link filled in if it has one. */
    fun paste(activity: Activity, added: (Place) -> Unit) {
        val dp = { v: Int -> PlentyUi.dp(activity, v) }
        var dialog: AlertDialog? = null
        val field = android.widget.EditText(activity).apply {
            hint = activity.getString(R.string.w_paste_hint)
            contentDescription = activity.getString(R.string.w_paste_place)
            inputType = android.text.InputType.TYPE_CLASS_TEXT or android.text.InputType.TYPE_TEXT_VARIATION_URI
            isSingleLine = true
            minHeight = dp(52)
            imeOptions = android.view.inputmethod.EditorInfo.IME_ACTION_DONE
            setTextColor(activity.getProperTextColor())
            PlentyUi.readableHint(this)
            setOnEditorActionListener { v, action, _ ->
                if (action != android.view.inputmethod.EditorInfo.IME_ACTION_DONE) return@setOnEditorActionListener false
                dialog?.dismiss()
                fromText(activity, v.text.toString(), added)
                true
            }
            val clip = (activity.getSystemService(android.content.Context.CLIPBOARD_SERVICE) as? android.content.ClipboardManager)?.primaryClip?.getItemAt(0)?.text?.toString()
            if (clip != null && (MapLinks.parse(clip) != null || MapLinks.needsLookup(clip) != null)) setText(clip.trim())
        }
        val box = LinearLayout(activity).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(dp(24), dp(4), dp(24), 0)
            addView(PlentyUi.text(activity, activity.getString(R.string.w_paste_text), 0.9f, activity.getProperTextColor()).apply { setPadding(0, 0, 0, dp(8)) })
            addView(field)
            addView(TextView(activity).apply {
                text = activity.getString(R.string.w_paste_info)
                textSize = 13f
                gravity = Gravity.START
                // readable on the card (WCAG AA), not see-through
                setTextColor(PlentyTheme.readableHint(activity.getProperTextColor(), PlentyUi.cardColor(activity)))
                setPadding(0, dp(10), 0, 0)
            })
        }
        dialog = PlentyAlertBuilder(activity).setTitle(R.string.w_paste_place).setView(android.widget.ScrollView(activity).apply { addView(box) })
            .setPositiveButton(R.string.w_add) { _, _ -> fromText(activity, field.text.toString(), added) }
            .setNegativeButton(android.R.string.cancel, null)
            .show()
    }
}
