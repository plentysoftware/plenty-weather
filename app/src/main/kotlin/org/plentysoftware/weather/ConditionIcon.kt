package org.plentysoftware.weather

import android.graphics.Canvas
import android.graphics.ColorFilter
import android.graphics.Paint
import android.graphics.Path
import android.graphics.PixelFormat
import android.graphics.RectF
import android.graphics.drawable.Drawable

/**
 * A weather picture for a [Condition], drawn in code so it's sharp at any size: sun, moon, clouds, rain, lightning,
 * fog, snow, wind. Colours are fixed (a gold sun, grey-white clouds, blue rain) so they read on any bar colour.
 */
class ConditionIcon(private val condition: Condition, private val night: Boolean, private val onDark: Boolean) : Drawable() {
    private val p = Paint(Paint.ANTI_ALIAS_FLAG)
    private val sun = 0xFFF5B82E.toInt()
    private val sunEdge = 0xFFE09A12.toInt()
    private val moon = 0xFFE8E2C8.toInt()
    private val cloudLight = if (onDark) 0xFFFFFFFF.toInt() else 0xFFB8C6D8.toInt()
    private val cloudDark = if (onDark) 0xFFC9D3DF.toInt() else 0xFF7D8DA3.toInt()
    private val rain = 0xFF4A90E2.toInt()
    private val bolt = 0xFFF5B82E.toInt()

    override fun draw(c: Canvas) {
        val b = bounds
        val s = minOf(b.width(), b.height()) / 24f
        c.save()
        c.translate(b.left + (b.width() - 24 * s) / 2, b.top + (b.height() - 24 * s) / 2)
        c.scale(s, s)
        when (condition) {
            Condition.CLEAR -> if (night) moon(c, 12f, 12f, 7f) else sun(c, 12f, 12f, 5.5f, rays = true)
            Condition.MOSTLY_CLEAR -> {
                if (night) moon(c, 10f, 10f, 6f) else sun(c, 10f, 10f, 5f, rays = true)
                cloud(c, 14f, 17f, 0.55f, cloudLight)
            }
            Condition.PARTLY_CLOUDY -> {
                if (night) moon(c, 9f, 9f, 5.5f) else sun(c, 9f, 9f, 4.6f, rays = true)
                cloud(c, 13.5f, 15.5f, 0.8f, cloudLight)
            }
            Condition.CLOUDY -> {
                cloud(c, 9.5f, 11f, 0.65f, cloudDark)
                cloud(c, 13f, 15.5f, 0.85f, cloudLight)
            }
            Condition.FOG, Condition.HAZE, Condition.DUST -> {
                cloud(c, 12f, 11f, 0.8f, if (condition == Condition.DUST) 0xFFD9B27C.toInt() else cloudLight)
                lines(c, listOf(16.5f, 19.5f), if (condition == Condition.DUST) 0xFFC28E4A.toInt() else cloudDark)
            }
            Condition.WIND -> wind(c)
            Condition.LIGHT_SHOWERS -> {
                if (!night) sun(c, 8f, 7f, 4f, rays = false)
                cloud(c, 13f, 12f, 0.8f, cloudLight)
                drops(c, listOf(10f, 15f), 1)
            }
            Condition.SHOWERS, Condition.RAIN -> {
                cloud(c, 12f, 11f, 0.9f, cloudDark)
                drops(c, listOf(8f, 12.5f, 17f), 1)
            }
            Condition.HEAVY_RAIN -> {
                cloud(c, 12f, 10f, 0.95f, cloudDark)
                drops(c, listOf(7f, 11f, 15f, 19f), 2)
            }
            Condition.STORM -> {
                cloud(c, 12f, 10f, 0.95f, cloudDark)
                lightning(c)
                drops(c, listOf(7f, 17f), 1)
            }
            Condition.HAIL -> {
                cloud(c, 12f, 10f, 0.95f, cloudDark)
                p.style = Paint.Style.FILL; p.color = 0xFFE8F1FA.toInt()
                listOf(8f to 18f, 12f to 20.5f, 16f to 18f).forEach { (x, y) -> c.drawCircle(x, y, 1.6f, p) }
                lightning(c)
            }
            Condition.SNOW, Condition.FROST -> {
                cloud(c, 12f, 10f, 0.9f, cloudLight)
                p.style = Paint.Style.STROKE; p.strokeWidth = 1.3f; p.color = 0xFF8FC1F0.toInt(); p.strokeCap = Paint.Cap.ROUND
                listOf(8f to 18.5f, 12f to 20.5f, 16f to 18.5f).forEach { (x, y) ->
                    c.drawLine(x - 1.8f, y, x + 1.8f, y, p); c.drawLine(x, y - 1.8f, x, y + 1.8f, p)
                }
            }
            Condition.CYCLONE -> cyclone(c)
            Condition.UNKNOWN -> cloud(c, 12f, 13f, 0.9f, cloudLight)
        }
        c.restore()
    }

    private fun sun(c: Canvas, x: Float, y: Float, r: Float, rays: Boolean) {
        p.style = Paint.Style.FILL
        p.color = sun
        c.drawCircle(x, y, r, p)
        p.style = Paint.Style.STROKE; p.strokeWidth = 0.8f; p.color = sunEdge
        c.drawCircle(x, y, r, p)
        if (rays) {
            p.strokeWidth = 1.6f; p.strokeCap = Paint.Cap.ROUND; p.color = sun
            for (i in 0 until 8) {
                val a = Math.toRadians(i * 45.0)
                val inner = r + 1.6f
                val outer = r + 3.4f
                c.drawLine(x + (inner * Math.cos(a)).toFloat(), y + (inner * Math.sin(a)).toFloat(),
                    x + (outer * Math.cos(a)).toFloat(), y + (outer * Math.sin(a)).toFloat(), p)
            }
        }
    }

    private fun moon(c: Canvas, x: Float, y: Float, r: Float) {
        p.style = Paint.Style.FILL
        p.color = moon
        val path = Path()
        path.addCircle(x, y, r, Path.Direction.CW)
        val cut = Path().apply { addCircle(x + r * 0.55f, y - r * 0.35f, r * 0.85f, Path.Direction.CW) }
        path.op(cut, Path.Op.DIFFERENCE)
        c.drawPath(path, p)
    }

    /** A rounded cloud centred on (x, y), [k] its size (1 = 20 units wide). */
    private fun cloud(c: Canvas, x: Float, y: Float, k: Float, color: Int) {
        p.style = Paint.Style.FILL
        p.color = color
        c.save()
        c.translate(x, y)
        c.scale(k, k)
        c.drawRoundRect(RectF(-10f, -1f, 10f, 5f), 3f, 3f, p)
        c.drawCircle(-4.5f, -1f, 4.2f, p)
        c.drawCircle(1.5f, -3f, 5.6f, p)
        c.drawCircle(6.5f, 0.5f, 3.6f, p)
        c.restore()
    }

    private fun drops(c: Canvas, xs: List<Float>, rows: Int) {
        p.style = Paint.Style.STROKE; p.strokeWidth = 1.6f; p.strokeCap = Paint.Cap.ROUND; p.color = rain
        xs.forEach { x ->
            c.drawLine(x, 17f, x - 1.2f, 20f, p)
            if (rows > 1) c.drawLine(x + 1.8f, 20.5f, x + 1f, 22.5f, p)
        }
    }

    private fun lightning(c: Canvas) {
        p.style = Paint.Style.FILL; p.color = bolt
        val path = Path().apply {
            moveTo(13f, 13.5f); lineTo(9.5f, 18.5f); lineTo(12f, 18.5f); lineTo(10.5f, 23f); lineTo(15.5f, 16.5f); lineTo(12.8f, 16.5f); lineTo(14.2f, 13.5f); close()
        }
        c.drawPath(path, p)
    }

    private fun lines(c: Canvas, ys: List<Float>, color: Int) {
        p.style = Paint.Style.STROKE; p.strokeWidth = 1.5f; p.strokeCap = Paint.Cap.ROUND; p.color = color
        ys.forEachIndexed { i, y -> c.drawLine(4f + i * 2, y, 20f - i * 2, y, p) }
    }

    private fun wind(c: Canvas) {
        p.style = Paint.Style.STROKE; p.strokeWidth = 1.7f; p.strokeCap = Paint.Cap.ROUND; p.color = cloudDark
        val a = Path().apply { moveTo(3f, 9f); lineTo(15f, 9f); cubicTo(19f, 9f, 19f, 4f, 15.5f, 4.5f) }
        val b = Path().apply { moveTo(3f, 13f); lineTo(19f, 13f); cubicTo(23f, 13f, 22.5f, 18.5f, 18.5f, 17.5f) }
        val d = Path().apply { moveTo(3f, 17f); lineTo(11f, 17f) }
        c.drawPath(a, p); c.drawPath(b, p); c.drawPath(d, p)
    }

    private fun cyclone(c: Canvas) {
        p.style = Paint.Style.STROKE; p.strokeWidth = 2f; p.strokeCap = Paint.Cap.ROUND; p.color = 0xFFD9361F.toInt()
        c.drawArc(RectF(5f, 5f, 19f, 19f), 200f, 220f, false, p)
        c.drawArc(RectF(8.5f, 8.5f, 15.5f, 15.5f), 20f, 220f, false, p)
        p.style = Paint.Style.FILL
        c.drawCircle(12f, 12f, 1.6f, p)
    }

    override fun setAlpha(alpha: Int) { p.alpha = alpha }
    override fun setColorFilter(colorFilter: ColorFilter?) { p.colorFilter = colorFilter }
    @Deprecated("Deprecated in Java")
    override fun getOpacity() = PixelFormat.TRANSLUCENT
}
