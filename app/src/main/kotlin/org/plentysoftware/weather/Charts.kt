package org.plentysoftware.weather

import android.annotation.SuppressLint
import android.content.Context
import android.graphics.Canvas
import android.graphics.Paint
import android.graphics.Path
import android.graphics.RectF
import android.view.View
import org.fossify.commons.extensions.getProperBackgroundColor
import org.fossify.commons.extensions.getProperTextColor
import org.plentysoftware.theme.PlentyTheme
import org.plentysoftware.ui.PlentyUi
import java.util.TimeZone
import kotlin.math.roundToInt

/** A day's low-to-high bar, placed on the week's whole range (warm colours for warm days). */
@SuppressLint("ViewConstructor")
class RangeBar(context: Context, private val lo: Double, private val hi: Double, private val min: Double?, private val max: Double?) : View(context) {
    private val p = Paint(Paint.ANTI_ALIAS_FLAG)
    private val track = PlentyTheme.mix(context.getProperTextColor(), context.getProperBackgroundColor(), 0.88f)

    init { importantForAccessibility = IMPORTANT_FOR_ACCESSIBILITY_NO }

    override fun onDraw(c: Canvas) {
        val r = height / 2f
        p.color = track
        c.drawRoundRect(RectF(0f, 0f, width.toFloat(), height.toFloat()), r, r, p)
        if (min == null || max == null || hi <= lo) return
        val span = hi - lo
        val a = ((min - lo) / span * width).toFloat()
        val b = ((max - lo) / span * width).toFloat().coerceAtLeast(a + height)
        p.color = when {
            max >= 35 -> 0xFFD9361F.toInt()
            max >= 28 -> 0xFFE8913A.toInt()
            max >= 18 -> 0xFFF5B82E.toInt()
            else -> 0xFF4A90E2.toInt()
        }
        c.drawRoundRect(RectF(a, 0f, b, height.toFloat()), r, r, p)
    }
}

/** A thin filled meter under a tile's number. */
@SuppressLint("ViewConstructor")
class Meter(context: Context, private val fill: Float) : View(context) {
    private val p = Paint(Paint.ANTI_ALIAS_FLAG)
    private val track = PlentyTheme.mix(context.getProperTextColor(), context.getProperBackgroundColor(), 0.88f)
    private val bar = PlentyTheme.buttonColor(context)

    init { importantForAccessibility = IMPORTANT_FOR_ACCESSIBILITY_NO }

    override fun onDraw(c: Canvas) {
        val r = height / 2f
        p.color = track
        c.drawRoundRect(RectF(0f, 0f, width.toFloat(), height.toFloat()), r, r, p)
        p.color = bar
        c.drawRoundRect(RectF(0f, 0f, (width * fill).coerceAtLeast(height.toFloat()), height.toFloat()), r, r, p)
    }
}

/** The next 24 hours as a line (temperature, wind, UV…) with rain chance as bars underneath. */
@SuppressLint("ViewConstructor")
class HourlyChart(
    context: Context,
    private val hours: List<Hour>,
    private val metric: String,
    private val units: Units,
    private val zone: TimeZone,
) : View(context) {
    private val p = Paint(Paint.ANTI_ALIAS_FLAG)
    private val text = context.getProperTextColor()
    private val muted = PlentyTheme.mix(text, context.getProperBackgroundColor(), 0.45f)
    private val bars = PlentyTheme.mix(PlentyTheme.buttonColor(context), context.getProperBackgroundColor(), 0.6f)
    private val line = when (metric) {
        "uv" -> 0xFFD9361F.toInt()
        "wind" -> PlentyTheme.buttonColor(context)
        "humidity" -> 0xFF4A90E2.toInt()
        else -> 0xFFE8913A.toInt()
    }

    init {
        contentDescription = when (metric) {
            "wind" -> "Wind over the next 24 hours"
            "uv" -> "UV over the next 24 hours"
            "humidity" -> "Humidity over the next 24 hours"
            "feels" -> "Feels-like temperature over the next 24 hours"
            else -> "Temperature and chance of rain over the next 24 hours"
        } + ": " + hours.filterIndexed { i, _ -> i % 3 == 0 }.joinToString(", ") { "${Words.hour(context, it.at, zone)} ${label(value(it))}" }
    }

    private fun value(h: Hour): Double? = when (metric) {
        "wind" -> h.windKmh
        "uv" -> h.uv
        "humidity" -> h.humidity?.toDouble()
        "feels" -> h.feelsC
        else -> h.tempC
    }

    private fun label(v: Double?): String = when (metric) {
        "wind" -> units.wind(v)
        "uv" -> v?.roundToInt()?.toString() ?: "–"
        "humidity" -> v?.let { "${it.roundToInt()}%" } ?: "–"
        else -> units.temp(v)
    }

    override fun onDraw(c: Canvas) {
        if (hours.size < 2) return
        val dp = PlentyUi.dp(context, 1).toFloat()
        val labelH = 16 * dp
        val top = 18 * dp
        val bottom = height - labelH
        val w = width.toFloat()
        val step = w / (hours.size - 1)
        // rain chance bars (temperature chart only)
        if (metric == "temp") {
            p.color = bars
            hours.forEachIndexed { i, h ->
                val ch = (h.rainChance ?: 0) / 100f
                if (ch > 0) c.drawRect(i * step - step * 0.3f, bottom - (bottom - top) * 0.45f * ch, i * step + step * 0.3f, bottom, p)
            }
        }
        val vals = hours.map { value(it) }
        val known = vals.filterNotNull()
        if (known.isEmpty()) return
        val lo = known.min()
        val hi = known.max().let { if (it - lo < 1) lo + 1 else it }
        fun y(v: Double) = (top + (bottom - top - 10 * dp) * (1 - (v - lo) / (hi - lo))).toFloat()
        val path = Path()
        var started = false
        vals.forEachIndexed { i, v ->
            v ?: return@forEachIndexed
            if (!started) { path.moveTo(i * step, y(v)); started = true } else path.lineTo(i * step, y(v))
        }
        p.style = Paint.Style.STROKE; p.strokeWidth = 3 * dp; p.color = line; p.strokeCap = Paint.Cap.ROUND; p.strokeJoin = Paint.Join.ROUND
        c.drawPath(path, p)
        p.style = Paint.Style.FILL
        p.textSize = 11 * dp
        // labels every 6 hours
        vals.forEachIndexed { i, v ->
            if (i % 6 != 0 && i != vals.size - 1) return@forEachIndexed
            val x = (i * step).coerceIn(14 * dp, w - 14 * dp)
            p.textAlign = Paint.Align.CENTER
            if (v != null) {
                p.color = text
                c.drawText(label(v), x, y(v) - 6 * dp, p)
            }
            if (i % 6 == 0) {
                p.color = muted
                c.drawText(Words.hour(context, hours[i].at, zone), x, height - 3 * dp, p)
            }
        }
    }
}
