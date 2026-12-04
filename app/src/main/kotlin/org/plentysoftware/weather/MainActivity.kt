package org.plentysoftware.weather

import android.content.ClipData
import android.content.ClipboardManager
import android.content.Context
import android.content.Intent
import android.content.res.ColorStateList
import android.content.res.Configuration
import android.graphics.Color
import android.graphics.Typeface
import android.graphics.drawable.RippleDrawable
import android.os.Bundle
import android.text.TextUtils
import android.util.TypedValue
import android.view.Gravity
import android.view.HapticFeedbackConstants
import android.view.View
import android.view.ViewGroup
import android.widget.FrameLayout
import android.widget.ImageView
import android.widget.LinearLayout
import android.widget.ScrollView
import android.widget.TextView
import androidx.core.view.ViewCompat
import androidx.core.view.WindowInsetsCompat
import androidx.core.widget.TextViewCompat
import com.google.android.material.bottomsheet.BottomSheetDialog
import org.plentysoftware.theme.PlentyTheme
import org.plentysoftware.ui.PlentyDialogs
import org.plentysoftware.ui.PlentyUi
import org.fossify.commons.activities.BaseSimpleActivity
import org.fossify.commons.extensions.getProperBackgroundColor
import org.fossify.commons.extensions.getProperTextColor
import org.fossify.commons.extensions.setNavigationBarAppearance
import org.fossify.commons.extensions.setStatusBarAppearance
import org.fossify.commons.extensions.toast
import java.text.DateFormat
import java.util.Date

abstract class CalcBaseActivity : BaseSimpleActivity() {
    override fun getAppIconIDs() = arrayListOf(R.mipmap.ic_launcher)
    override fun getAppLauncherName() = getString(R.string.app_launcher_name)
    override fun getRepositoryName() = null
}

/**
 * Plenty Weather: the display card, then the keys. In portrait the Scientific button opens three rows of
 * scientific keys above the normal ones; turned on its side, everything shows at once.
 */
class MainActivity : CalcBaseActivity() {
    private val prefs by lazy { CalcPrefs(this) }
    private val keys = ArrayList<String>()
    private var answer = 0.0
    private var shownAnswer = false
    private var doneSum = ""
    private var problem: String? = null
    private var second = false

    private lateinit var exprLine: TextView
    private lateinit var resultLine: TextView
    private lateinit var earlierLine: TextView
    private lateinit var angleChip: TextView
    private lateinit var displayBox: LinearLayout
    private var displayHead: View? = null
    /** How tight the display is: 0 roomy, 1 tight (no Earlier line, smaller), 2 very tight (one line, no DEG chip). -1: not measured yet. */
    private var fit = -1
    private var sciPanel: View? = null
    private var sciPill: TextView? = null
    private val secondKeys = ArrayList<Pair<TextView, Pair<String, String>>>()
    private var angleKey: TextView? = null

    private val landscape get() = resources.configuration.orientation == Configuration.ORIENTATION_LANDSCAPE

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        keys.addAll(savedInstanceState?.getStringArrayList("keys") ?: prefs.keys)
        answer = savedInstanceState?.getDouble("answer") ?: prefs.ans
        shownAnswer = savedInstanceState?.getBoolean("shown") ?: false
        doneSum = savedInstanceState?.getString("sum") ?: ""
        // turned on its side mid-sum: "Can't divide by 0" and the 2nd keys stay as they were
        problem = savedInstanceState?.getString("problem")
        second = savedInstanceState?.getBoolean("second") ?: false
        // a sum saved by an older version, or left far too long, is cut back rather than slowing every key
        while (keys.size > Calc.MAX_KEYS) keys.removeAt(keys.size - 1)
        build()
        org.plentysoftware.welcome.PlentyWelcome.maybeShow(this)
    }

    override fun onSaveInstanceState(outState: Bundle) {
        super.onSaveInstanceState(outState)
        outState.putStringArrayList("keys", keys)
        outState.putDouble("answer", answer)
        outState.putBoolean("shown", shownAnswer)
        outState.putString("sum", doneSum)
        outState.putString("problem", problem)
        outState.putBoolean("second", second)
    }

    override fun onResume() {
        super.onResume()
        // colours or settings may have changed in Settings
        build()
        val page = getProperBackgroundColor()
        window.setStatusBarAppearance(page)
        window.setNavigationBarAppearance(page)
    }

    override fun onPause() {
        super.onPause()
        prefs.keys = keys
        prefs.ans = answer
    }

    // ---------------------------------------------------------------- colours

    private val page get() = getProperBackgroundColor()
    private val card get() = PlentyUi.cardColor(this)
    private val text get() = getProperTextColor()
    private val muted get() = PlentyTheme.mix(text, page, 0.38f)
    private val accent get() = PlentyTheme.buttonColor(this)
    private val hc get() = PlentyTheme.highContrast(this)
    private val opBg get() = if (PlentyTheme.isSimple(this)) card else PlentyTheme.mix(card, accent, if (PlentyTheme.isDark(this)) 0.30f else 0.22f)
    private val opText get() = PlentyTheme.readableAccent(accent, opBg, true)
    private val sciBg get() = PlentyTheme.mix(page, accent, if (PlentyTheme.isDark(this)) 0.16f else 0.10f)
    private val clearBg get() = PlentyTheme.mix(card, 0xFFE5534B.toInt(), if (PlentyTheme.isDark(this)) 0.30f else 0.20f)
    private val clearText get() = PlentyTheme.readableAccent(0xFFC23A2E.toInt(), clearBg, true)

    private fun dp(v: Int) = PlentyUi.dp(this, v)

    // ---------------------------------------------------------------- the screen

    private fun build() {
        fit = -1
        secondKeys.clear()
        angleKey = null
        val root = LinearLayout(this).apply {
            orientation = if (landscape) LinearLayout.HORIZONTAL else LinearLayout.VERTICAL
            setBackgroundColor(page)
        }
        val pad = dp(if (landscape) 12 else 16)
        // Start with a safe guess (status bar + nav bar) so nothing sits under the bars,
        // then swap in the real insets once the window hands them over.
        fun bar(name: String): Int {
            val id = resources.getIdentifier(name, "dimen", "android")
            return if (id > 0) resources.getDimensionPixelSize(id) else dp(24)
        }
        root.setPadding(pad, bar("status_bar_height") + dp(8), pad, bar("navigation_bar_height") + pad)
        ViewCompat.setOnApplyWindowInsetsListener(root) { v, insets ->
            val b = insets.getInsets(WindowInsetsCompat.Type.systemBars() or WindowInsetsCompat.Type.displayCutout())
            v.setPadding(b.left + pad, b.top + dp(8), b.right + pad, b.bottom + pad)
            insets
        }
        if (landscape) buildLandscape(root) else buildPortrait(root)
        relabel()
        setContentView(root)
        ViewCompat.requestApplyInsets(root)
        refresh()
    }

    private fun buildPortrait(root: LinearLayout) {
        // History, Scientific, Settings
        val top = LinearLayout(this).apply { orientation = LinearLayout.HORIZONTAL; gravity = Gravity.CENTER_VERTICAL }
        top.addView(squareButton(R.drawable.calc_ic_history, getString(R.string.calc_history)) { showHistory() })
        top.addView(View(this), LinearLayout.LayoutParams(0, 1, 1f))
        val pill = TextView(this).apply {
            text = getString(R.string.calc_scientific)
            textSize = 15f
            setTypeface(typeface, Typeface.BOLD)
            gravity = Gravity.CENTER
            setPadding(dp(16), 0, dp(16), 0)
            minHeight = dp(44)
            isClickable = true
            isFocusable = true
            setOnClickListener {
                prefs.scientific = !prefs.scientific
                tap(it)
                showSci()
            }
        }
        sciPill = pill
        top.addView(pill, LinearLayout.LayoutParams(ViewGroup.LayoutParams.WRAP_CONTENT, dp(44)).apply { marginEnd = dp(8) })
        top.addView(squareButton(org.fossify.commons.R.drawable.ic_settings_cog_vector, getString(R.string.calc_settings)) {
            startActivity(Intent(this, CalcSettingsActivity::class.java))
        })
        root.addView(top, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT))

        root.addView(display(), LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, 0, 1f).apply { topMargin = dp(14) })

        // a short phone gets slightly shorter scientific keys, so the sum above them still has room
        val short = resources.configuration.screenHeightDp < 700
        val sci = grid(5, sciKeysPortrait(), keyHeight = if (short) 40 else 46, gap = if (short) 6 else 8, sci = true)
        sciPanel = sci
        root.addView(sci, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT).apply { topMargin = dp(14) })

        val pad = keypad(rowWeight = true, gap = 12)
        root.addView(pad, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, 0, 1.45f).apply { topMargin = dp(14) })
        showSci()
    }

    private fun buildLandscape(root: LinearLayout) {
        root.addView(display(withTools = true), LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.MATCH_PARENT, 0.82f))
        val sci = grid(5, sciKeysPortrait() + sciKeysMore(), keyHeight = 0, gap = 8, sci = true, fill = true)
        root.addView(sci, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.MATCH_PARENT, 1.05f).apply { marginStart = dp(12) })
        root.addView(keypad(rowWeight = true, gap = 8), LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.MATCH_PARENT, 1f).apply { marginStart = dp(12) })
    }

    private fun showSci() {
        val on = prefs.scientific
        sciPanel?.visibility = if (on) View.VISIBLE else View.GONE
        sciPill?.apply {
            background = ripple(if (on) accent else sciBgStrong(), 22)
            setTextColor(if (on) PlentyTheme.onColor(accent) else opText)
            contentDescription = getString(if (on) R.string.calc_hide_scientific else R.string.calc_show_scientific)
            setCompoundDrawablesRelativeWithIntrinsicBounds(if (on) R.drawable.calc_ic_up else R.drawable.calc_ic_down, 0, 0, 0)
            compoundDrawablePadding = dp(6)
            TextViewCompat.setCompoundDrawableTintList(this, ColorStateList.valueOf(if (on) PlentyTheme.onColor(accent) else opText))
        }
    }

    private fun sciBgStrong() = PlentyTheme.mix(page, accent, if (PlentyTheme.isDark(this)) 0.26f else 0.2f)

    private fun display(withTools: Boolean = false): View {
        val box = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            gravity = Gravity.BOTTOM or Gravity.END
            setPadding(dp(22), dp(18), dp(22), dp(20))
            background = PlentyUi.rounded(this@MainActivity, card, 28, stroke = if (hc || PlentyTheme.isSimple(this@MainActivity)) muted else 0)
        }
        val head = LinearLayout(this).apply { orientation = LinearLayout.HORIZONTAL; gravity = Gravity.CENTER_VERTICAL }
        angleChip = TextView(this).apply {
            textSize = 12f
            setTypeface(typeface, Typeface.BOLD)
            setPadding(dp(10), dp(4), dp(10), dp(4))
            background = PlentyUi.rounded(this@MainActivity, opBg, 10)
            setTextColor(opText)
        }
        displayHead = head
        head.addView(angleChip)
        head.addView(View(this), LinearLayout.LayoutParams(0, 1, 1f))
        if (withTools) {
            head.addView(squareButton(R.drawable.calc_ic_history, getString(R.string.calc_history), bg = page) { showHistory() })
            head.addView(squareButton(org.fossify.commons.R.drawable.ic_settings_cog_vector, getString(R.string.calc_settings), bg = page) {
                startActivity(Intent(this, CalcSettingsActivity::class.java))
            }, LinearLayout.LayoutParams(ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT).apply { marginStart = dp(6) })
        }
        box.addView(head, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT))
        box.addView(View(this), LinearLayout.LayoutParams(1, 0, 1f))
        earlierLine = TextView(this).apply {
            textSize = 14f
            setTextColor(muted)
            gravity = Gravity.END
            maxLines = 1
            ellipsize = TextUtils.TruncateAt.START
        }
        box.addView(earlierLine, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT))
        exprLine = TextView(this).apply {
            gravity = Gravity.END
            maxLines = 3
            ellipsize = TextUtils.TruncateAt.START
        }
        box.addView(exprLine, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT).apply { topMargin = dp(4) })
        resultLine = TextView(this).apply {
            gravity = Gravity.END
            maxLines = 1
            includeFontPadding = false
        }
        box.addView(resultLine, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, dp(if (landscape) 56 else 76)).apply { topMargin = dp(6) })
        TextViewCompat.setAutoSizeTextTypeUniformWithConfiguration(resultLine, 20, if (landscape) 44 else 64, 2, TypedValue.COMPLEX_UNIT_SP)
        // hold for Copy (the answer) and Paste (a number or a sum copied from anywhere)
        box.setOnLongClickListener { v ->
            tap(v)
            copyOrPaste(v)
            true
        }
        box.contentDescription = getString(R.string.calc_display)
        displayBox = box
        // a short screen (a small phone with the scientific keys open, large text): the display goes compact rather
        // than cutting the sum off at the top
        box.addOnLayoutChangeListener { v, _, top, _, bottom, _, oldTop, _, oldBottom ->
            if (bottom - top == oldBottom - oldTop && fit >= 0) return@addOnLayoutChangeListener
            val scale = resources.configuration.fontScale.coerceAtLeast(1f)
            val heightDp = (bottom - top) / resources.displayMetrics.density / scale
            val f = when {
                heightDp < 150 -> 2
                heightDp < 215 -> 1
                else -> 0
            }
            if (f != fit) {
                fit = f
                v.post { applyFit(); refresh() }
            }
        }
        return box
    }

    private fun applyFit() {
        val f = fit.coerceAtLeast(0)
        displayBox.setPadding(dp(22), dp(if (f > 0) 12 else 18), dp(22), dp(if (f > 0) 12 else 20))
        displayHead?.visibility = if (f == 2 && !landscape) View.GONE else View.VISIBLE
        exprLine.maxLines = 3 - f
        val height = when (f) {
            0 -> if (landscape) 56 else 76
            1 -> 56
            else -> 44
        }
        val biggest = when (f) {
            0 -> if (landscape) 44 else 64
            1 -> 44
            else -> 34
        }
        resultLine.layoutParams = resultLine.layoutParams.apply { this.height = dp(height) }
        TextViewCompat.setAutoSizeTextTypeUniformWithConfiguration(resultLine, 16, biggest, 2, TypedValue.COMPLEX_UNIT_SP)
    }

    private fun squareButton(icon: Int, description: String, bg: Int = card, onClick: () -> Unit) = ImageView(this).apply {
        setImageResource(icon)
        imageTintList = ColorStateList.valueOf(PlentyTheme.readableAccent(accent, bg, true))
        scaleType = ImageView.ScaleType.CENTER
        contentDescription = description
        background = ripple(bg, 14)
        layoutParams = LinearLayout.LayoutParams(dp(44), dp(44))
        setOnClickListener { tap(it); onClick() }
    }

    // ---------------------------------------------------------------- keys

    private enum class Kind { NUM, OP, CLEAR, EQ, SCI }

    private class Key(val label: String, val kind: Kind, val spoken: String? = null, val icon: Int = 0, val second: Pair<String, String>? = null, val angle: Boolean = false, val long: (() -> Unit)? = null, val press: () -> Unit)

    private fun keypad(rowWeight: Boolean, gap: Int): View {
        val k = listOf(
            Key("AC", Kind.CLEAR, getString(R.string.calc_clear)) { clearAll() },
            Key("( )", Kind.OP, getString(R.string.calc_brackets)) { bracket() },
            Key("%", Kind.OP, getString(R.string.calc_percent)) { postfix(Calc.PCT) },
            Key(Calc.DIV, Kind.OP, getString(R.string.calc_divide)) { operator(Calc.DIV) },
            num("7"), num("8"), num("9"),
            Key(Calc.MUL, Kind.OP, getString(R.string.calc_times)) { operator(Calc.MUL) },
            num("4"), num("5"), num("6"),
            Key(Calc.SUB, Kind.OP, getString(R.string.calc_minus)) { operator(Calc.SUB) },
            num("1"), num("2"), num("3"),
            Key(Calc.ADD, Kind.OP, getString(R.string.calc_plus)) { operator(Calc.ADD) },
            num("0"),
            Key(".", Kind.NUM, getString(R.string.calc_point)) { point() },
            Key("", Kind.NUM, getString(R.string.calc_delete), icon = R.drawable.calc_ic_backspace, long = { clearAll() }) { backspace() },
            Key("=", Kind.EQ, getString(R.string.calc_equals)) { equals() },
        )
        return grid(4, k, keyHeight = 0, gap = gap, sci = false, fill = rowWeight)
    }

    private fun num(d: String) = Key(d, Kind.NUM) { digit(d) }

    private fun sciKeysPortrait() = listOf(
        Key("2nd", Kind.SCI, getString(R.string.calc_second)) { second = !second; relabel() },
        Key(if (prefs.degrees) "Deg" else "Rad", Kind.SCI, getString(R.string.calc_angles), angle = true) {
            prefs.degrees = !prefs.degrees
            relabel()
            refresh()
        },
        fn("sin(", "sin⁻¹("), fn("cos(", "cos⁻¹("), fn("tan(", "tan⁻¹("),
        Key("xʸ", Kind.SCI, getString(R.string.calc_power)) { operator(Calc.POW) },
        fn("log(", "10ˣ"), fn("ln(", "eˣ"),
        Key("(", Kind.SCI) { add(Calc.OPEN) },
        Key(")", Kind.SCI) { add(Calc.CLOSE) },
        fn("√(", "abs("),
        Key("x²", Kind.SCI, getString(R.string.calc_squared)) { postfix(Calc.SQUARE) },
        Key("π", Kind.SCI, getString(R.string.calc_pi)) { constant(Calc.PI_KEY) },
        Key("e", Kind.SCI, getString(R.string.calc_e)) { constant(Calc.E_KEY) },
        Key("!", Kind.SCI, getString(R.string.calc_factorial)) { postfix(Calc.FACT) },
    )

    private fun sciKeysMore() = listOf(
        Key("1/x", Kind.SCI, getString(R.string.calc_inverse)) { postfix(Calc.INVERSE) },
        Key("eˣ", Kind.SCI) { function("exp(") },
        Key("10ˣ", Kind.SCI) { tenTo() },
        Key("|x|", Kind.SCI, getString(R.string.calc_abs)) { function("abs(") },
        Key("Ans", Kind.SCI, getString(R.string.calc_ans)) { constant(Calc.ANS) },
        Key("EE", Kind.SCI, getString(R.string.calc_ee)) { exponent() },
        Key("sin⁻¹", Kind.SCI) { function("sin⁻¹(") },
        Key("cos⁻¹", Kind.SCI) { function("cos⁻¹(") },
        Key("tan⁻¹", Kind.SCI) { function("tan⁻¹(") },
        Key("Rand", Kind.SCI, getString(R.string.calc_random)) { constant(Calc.RAND) },
    )

    /** A function key, and what it becomes with 2nd on. */
    private fun fn(main: String, other: String): Key {
        val label = main.removeSuffix("(")
        val otherLabel = other.removeSuffix("(")
        return Key(label, Kind.SCI, second = label to otherLabel) {
            val k = if (second) other else main
            when (k) {
                "10ˣ" -> tenTo()
                "eˣ" -> function("exp(")
                "x²" -> postfix(Calc.SQUARE)
                else -> function(k)
            }
            if (second) { second = false; relabel() }
        }
    }

    private fun grid(columns: Int, list: List<Key>, keyHeight: Int, gap: Int, sci: Boolean, fill: Boolean = false): View {
        val col = LinearLayout(this).apply { orientation = LinearLayout.VERTICAL }
        list.chunked(columns).forEachIndexed { r, rowKeys ->
            val row = LinearLayout(this).apply { orientation = LinearLayout.HORIZONTAL }
            rowKeys.forEachIndexed { c, key ->
                row.addView(keyView(key, sci), LinearLayout.LayoutParams(0, if (fill) ViewGroup.LayoutParams.MATCH_PARENT else dp(keyHeight), 1f).apply {
                    if (c > 0) marginStart = dp(gap)
                })
            }
            col.addView(row, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, if (fill) 0 else ViewGroup.LayoutParams.WRAP_CONTENT, if (fill) 1f else 0f).apply {
                if (r > 0) topMargin = dp(gap)
            })
        }
        return col
    }

    private fun keyView(key: Key, sci: Boolean): View {
        val (bg, fg) = when (key.kind) {
            Kind.NUM -> card to text
            Kind.OP -> opBg to opText
            Kind.CLEAR -> clearBg to clearText
            Kind.EQ -> accent to PlentyTheme.onColor(accent)
            Kind.SCI -> sciBg to PlentyTheme.readableAccent(accent, sciBg, true)
        }
        val radius = if (sci) 16 else 24
        val v: View = if (key.icon != 0) {
            ImageView(this).apply {
                setImageResource(key.icon)
                imageTintList = ColorStateList.valueOf(fg)
                scaleType = ImageView.ScaleType.CENTER
            }
        } else {
            TextView(this).apply {
                text = key.label
                gravity = Gravity.CENTER
                setTextColor(fg)
                includeFontPadding = false
                maxLines = 1
                textSize = when {
                    sci -> if (key.label.length > 3) 14f else 16f
                    key.kind == Kind.NUM -> 28f
                    key.label.length > 1 -> 21f
                    else -> 27f
                }
                if (key.kind != Kind.NUM || sci) setTypeface(typeface, Typeface.BOLD)
                key.second?.let { secondKeys.add(this to it) }
                if (key.angle) angleKey = this
            }
        }
        v.background = ripple(bg, radius)
        if (PlentyTheme.isSimple(this) || hc) v.background = ripple(bg, radius, stroke = muted)
        v.isClickable = true
        v.isFocusable = true
        v.contentDescription = key.spoken ?: key.label
        ViewCompat.setAccessibilityDelegate(v, object : androidx.core.view.AccessibilityDelegateCompat() {
            override fun onInitializeAccessibilityNodeInfo(host: View, info: androidx.core.view.accessibility.AccessibilityNodeInfoCompat) {
                super.onInitializeAccessibilityNodeInfo(host, info)
                info.className = "android.widget.Button"
            }
        })
        v.setOnClickListener {
            tap(it)
            problem = null
            key.press()
            refresh()
        }
        key.long?.let { l -> v.setOnLongClickListener { tap(it); l(); refresh(); true } }
        return v
    }

    private fun ripple(color: Int, radius: Int, stroke: Int = 0): RippleDrawable {
        val r = PlentyTheme.mix(color, if (PlentyTheme.luminance(color) > 0.5) Color.BLACK else Color.WHITE, 0.18f)
        return RippleDrawable(ColorStateList.valueOf(r), PlentyUi.rounded(this, color, radius, stroke = stroke), null)
    }

    private fun relabel() {
        secondKeys.forEach { (v, labels) -> v.text = if (second) labels.second else labels.first }
        angleKey?.text = if (prefs.degrees) "Deg" else "Rad"
    }

    private fun tap(v: View) {
        if (prefs.vibrate) v.performHapticFeedback(HapticFeedbackConstants.KEYBOARD_TAP)
    }

    // ---------------------------------------------------------------- what the keys do

    /** After an answer: a digit starts a new sum; an operator carries on from the answer. */
    private fun startFresh(fromAnswer: Boolean) {
        if (!shownAnswer) return
        keys.clear()
        if (fromAnswer) keys.addAll(Calc.keysFor(answer))
        shownAnswer = false
    }

    /** Room for [n] more keys (a sum stops at [Calc.MAX_KEYS]). */
    private fun room(n: Int = 1) = keys.size + n <= Calc.MAX_KEYS

    private fun add(k: String) {
        startFresh(fromAnswer = k == Calc.CLOSE)
        if (room()) keys.add(k)
    }

    private fun digit(d: String) {
        startFresh(false)
        // 0 then 5 is 5, not 05
        if (currentNumber() == "0" && keys.lastOrNull() == "0") keys.removeAt(keys.size - 1)
        if (room()) keys.add(d)
    }

    private fun point() {
        startFresh(false)
        if (currentNumber().contains('.') || currentNumber().contains('E') || !room(2)) return
        if (currentNumber().isEmpty()) keys.add("0")
        keys.add(".")
    }

    private fun exponent() {
        startFresh(true)
        val n = currentNumber()
        if (n.isEmpty() || n.contains('E') || !room()) return
        keys.add(Calc.EXP)
    }

    /** The digits being typed (back to the last operator). */
    private fun currentNumber(): String {
        val sb = StringBuilder()
        for (k in keys.asReversed()) {
            if (k.length == 1 && (k[0].isDigit() || k == ".")) sb.insert(0, k)
            else if (k == Calc.EXP) sb.insert(0, 'E')
            else if (k == Calc.SUB && sb.startsWith("E").not() && keys.getOrNull(keys.size - sb.length - 2) == Calc.EXP) sb.insert(0, k)
            else break
        }
        return sb.toString()
    }

    private fun operator(op: String) {
        startFresh(true)
        if (!room(2)) return
        val last = keys.lastOrNull()
        when {
            last == null -> {
                if (op == Calc.SUB) keys.add(op) else { keys.addAll(Calc.keysFor(answer.takeIf { it != 0.0 } ?: 0.0)); keys.add(op) }
            }
            last in Calc.OPERATORS -> {
                // × then − is "times minus" (a negative number); otherwise the new operator replaces the old one
                if (op == Calc.SUB && last != Calc.SUB && last != Calc.ADD) keys.add(op)
                else {
                    keys.removeAt(keys.size - 1)
                    if (keys.lastOrNull() in Calc.OPERATORS) keys.removeAt(keys.size - 1)
                    if (keys.isNotEmpty() || op == Calc.SUB) keys.add(op)
                }
            }
            last.endsWith("(") || last == Calc.EXP -> if (op == Calc.SUB) keys.add(op)
            last == "." -> { keys.add("0"); keys.add(op) }
            else -> keys.add(op)
        }
    }

    private fun postfix(p: String) {
        startFresh(true)
        val last = keys.lastOrNull() ?: return
        if (last in Calc.OPERATORS || last.endsWith("(") || last == Calc.EXP || !room()) return
        keys.add(p)
    }

    private fun function(f: String) {
        startFresh(false)
        if (room()) keys.add(f)
    }

    private fun tenTo() {
        startFresh(false)
        if (room(4)) keys.addAll(listOf("1", "0", Calc.POW, Calc.OPEN))
    }

    private fun constant(c: String) {
        startFresh(false)
        if (room()) keys.add(c)
    }

    private fun bracket() {
        startFresh(true)
        val open = keys.count { it.endsWith("(") }
        val close = keys.count { it == Calc.CLOSE }
        val last = keys.lastOrNull()
        val endsValue = last != null && last !in Calc.OPERATORS && !last.endsWith("(") && last != Calc.EXP
        if (room()) keys.add(if (open > close && endsValue) Calc.CLOSE else Calc.OPEN)
    }

    private fun backspace() {
        if (shownAnswer) {
            clearAll()
            return
        }
        if (keys.isNotEmpty()) keys.removeAt(keys.size - 1)
    }

    private fun clearAll() {
        keys.clear()
        shownAnswer = false
        doneSum = ""
        problem = null
    }

    private fun equals() {
        if (shownAnswer || keys.isEmpty()) return
        try {
            val v = Calc.evaluate(keys, prefs.degrees, answer)
            val sum = Calc.show(keys, prefs.grouping)
            CalcHistory.add(this, CalcHistory.Entry(sum, ArrayList(keys), v, System.currentTimeMillis()))
            answer = v
            doneSum = sum
            shownAnswer = true
            keys.clear()
            keys.addAll(Calc.keysFor(v))
            announce(Calc.format(v, prefs.placesOrNull, prefs.grouping))
        } catch (e: Calc.Problem) {
            problem = whyText(e.why)
            announce(problem!!)
        }
    }

    private fun whyText(why: Calc.Why) = getString(when (why) {
        Calc.Why.DIVIDE_BY_ZERO -> R.string.calc_divide_by_zero
        Calc.Why.NOT_A_NUMBER -> R.string.calc_not_a_number
        Calc.Why.TOO_BIG -> R.string.calc_too_big
        Calc.Why.INCOMPLETE -> R.string.calc_incomplete
    })

    private fun announce(s: String) {
        resultLine.announceForAccessibility(s)
    }

    // ---------------------------------------------------------------- showing it

    private fun currentNumberText(): String = if (shownAnswer) Calc.format(answer, prefs.placesOrNull, false).replace("−", "-") else
        try {
            Calc.format(Calc.evaluate(keys, prefs.degrees, answer), prefs.placesOrNull, false).replace("−", "-")
        } catch (_: Exception) {
            ""
        }

    private fun refresh() {
        angleChip.text = if (prefs.degrees) "DEG" else "RAD"
        angleChip.contentDescription = getString(if (prefs.degrees) R.string.calc_in_degrees else R.string.calc_in_radians)
        angleChip.visibility = if (landscape || prefs.scientific || keys.any { it.endsWith("(") && it.length > 1 }) View.VISIBLE else View.INVISIBLE
        val last = CalcHistory.all(this).firstOrNull()
        earlierLine.text = if (!shownAnswer && last != null) getString(R.string.calc_earlier, last.sum, Calc.format(last.answer, prefs.placesOrNull, prefs.grouping)) else ""
        earlierLine.visibility = if (earlierLine.text.isNullOrEmpty() || fit > 0) View.GONE else View.VISIBLE
        // the biggest the sum's text can be: smaller when the display is short
        val cap = when (fit) {
            1 -> 26f
            2 -> 22f
            else -> 32f
        }
        val grouping = prefs.grouping
        when {
            shownAnswer -> {
                exprLine.text = "$doneSum ="
                exprLine.setTextColor(muted)
                exprLine.textSize = minOf(22f, cap)
                resultLine.text = Calc.format(answer, prefs.placesOrNull, grouping)
                resultLine.setTextColor(text)
                resultLine.setTypeface(Typeface.DEFAULT, Typeface.NORMAL)
            }
            problem != null -> {
                exprLine.text = Calc.show(keys, grouping)
                exprLine.setTextColor(text)
                exprLine.textSize = minOf(28f, cap)
                resultLine.text = problem
                resultLine.setTextColor(clearText)
            }
            else -> {
                exprLine.text = Calc.show(keys, grouping).ifEmpty { "0" }
                exprLine.setTextColor(if (keys.isEmpty()) muted else text)
                exprLine.textSize = minOf(if (keys.size > 24) 24f else 32f, cap)
                val preview = if (Calc.looksFinished(keys)) try {
                    "= " + Calc.format(Calc.evaluate(keys, prefs.degrees, answer), prefs.placesOrNull, grouping)
                } catch (_: Calc.Problem) {
                    ""
                } else ""
                resultLine.text = preview
                resultLine.setTextColor(muted)
            }
        }
        exprLine.contentDescription = exprLine.text.toString().replace("−", getString(R.string.calc_minus)).replace("×", getString(R.string.calc_times)).replace("÷", getString(R.string.calc_divide))
    }

    /** Hold the display: Copy the answer, or Paste a number or sum copied from anywhere. */
    private fun copyOrPaste(anchor: View) {
        val answerText = if (shownAnswer || problem == null) currentNumberText() else ""
        val menu = android.widget.PopupMenu(this, anchor, Gravity.END)
        menu.menu.add(0, 1, 0, getString(R.string.calc_copy)).isEnabled = answerText.isNotEmpty()
        menu.menu.add(0, 2, 1, getString(R.string.calc_paste)).isEnabled = clipboard()?.hasPrimaryClip() == true
        menu.setOnMenuItemClickListener {
            if (it.itemId == 1) copy(answerText) else paste()
            true
        }
        menu.show()
    }

    private fun clipboard() = getSystemService(Context.CLIPBOARD_SERVICE) as? ClipboardManager

    /**
     * Pastes what's copied: on its own it starts a new sum, after an operator or a bracket it goes on the end (so
     * "100 × " then Paste works out 100 times the pasted number). Anything that isn't a sum is turned away.
     */
    private fun paste() {
        val text = try {
            clipboard()?.primaryClip?.takeIf { it.itemCount > 0 }?.getItemAt(0)?.coerceToText(this)
        } catch (_: Exception) {
            null
        }
        when (val r = Calc.fromText(text)) {
            is Calc.Pasted.TooLong -> toast(R.string.calc_paste_too_long)
            is Calc.Pasted.NotASum -> toast(R.string.calc_paste_not_a_sum)
            is Calc.Pasted.Keys -> {
                val last = keys.lastOrNull()
                val carryOn = !shownAnswer && last != null && (last in Calc.OPERATORS || last.endsWith("(") || last == Calc.OPEN)
                if (!carryOn) {
                    keys.clear()
                    shownAnswer = false
                }
                if (!room(r.keys.size)) {
                    toast(R.string.calc_paste_too_long)
                    return
                }
                keys.addAll(r.keys)
                problem = null
                refresh()
            }
        }
    }

    private fun copy(s: String) {
        if (s.isEmpty()) return
        try {
            clipboard()?.setPrimaryClip(ClipData.newPlainText(getString(R.string.app_name), s))
        } catch (_: Exception) {
            return
        }
        toast(getString(R.string.calc_copied, s))
    }

    // ---------------------------------------------------------------- history

    private fun showHistory() {
        val sheet = BottomSheetDialog(this)
        val list = CalcHistory.all(this)
        val box = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(dp(20), dp(10), dp(20), dp(20))
            background = PlentyUi.rounded(this@MainActivity, page, 28, bottom = false)
        }
        box.addView(View(this).apply { background = PlentyUi.rounded(this@MainActivity, muted, 3) }, LinearLayout.LayoutParams(dp(40), dp(5)).apply { gravity = Gravity.CENTER_HORIZONTAL; bottomMargin = dp(12) })
        val head = LinearLayout(this).apply { orientation = LinearLayout.HORIZONTAL; gravity = Gravity.CENTER_VERTICAL }
        head.addView(PlentyUi.text(this, getString(R.string.calc_history), 1.3f, bold = true), LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
        if (list.isNotEmpty()) {
            head.addView(TextView(this).apply {
                text = getString(R.string.calc_clear_history)
                setTextColor(PlentyTheme.textAccent(this@MainActivity))
                setTypeface(typeface, Typeface.BOLD)
                minHeight = dp(44)
                gravity = Gravity.CENTER
                setPadding(dp(12), 0, dp(12), 0)
                setOnClickListener {
                    PlentyDialogs.show(this@MainActivity, getString(R.string.calc_clear_history), getString(R.string.calc_clear_history_sure), getString(R.string.calc_clear), {
                        CalcHistory.clear(this@MainActivity)
                        sheet.dismiss()
                        refresh()
                    }, getString(android.R.string.cancel))
                }
            })
        }
        box.addView(head)
        if (list.isEmpty()) {
            box.addView(PlentyUi.text(this, getString(R.string.calc_history_empty), 0.95f, muted).apply { setPadding(0, dp(24), 0, dp(32)); gravity = Gravity.CENTER })
        } else {
            val rows = LinearLayout(this).apply { orientation = LinearLayout.VERTICAL }
            val when_ = DateFormat.getDateTimeInstance(DateFormat.MEDIUM, DateFormat.SHORT)
            list.forEach { e ->
                val row = LinearLayout(this).apply {
                    orientation = LinearLayout.VERTICAL
                    gravity = Gravity.END
                    setPadding(dp(16), dp(12), dp(16), dp(12))
                    background = ripple(card, 18)
                    isClickable = true
                    setOnClickListener {
                        useAnswer(e.answer)
                        sheet.dismiss()
                    }
                    setOnLongClickListener {
                        copy(Calc.format(e.answer, prefs.placesOrNull, false).replace("−", "-"))
                        true
                    }
                }
                row.addView(PlentyUi.text(this, when_.format(Date(e.at)), 0.75f, muted).apply { gravity = Gravity.START }, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT))
                row.addView(PlentyUi.text(this, e.sum, 0.95f, muted).apply { gravity = Gravity.END })
                row.addView(PlentyUi.text(this, "= " + Calc.format(e.answer, prefs.placesOrNull, prefs.grouping), 1.25f, text, bold = true).apply { gravity = Gravity.END })
                row.contentDescription = getString(R.string.calc_history_row, e.sum, Calc.format(e.answer, prefs.placesOrNull, prefs.grouping))
                rows.addView(row, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT).apply { topMargin = dp(8) })
            }
            box.addView(ScrollView(this).apply { addView(rows) }, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT))
            box.addView(PlentyUi.text(this, getString(R.string.calc_history_tip), 0.8f, muted).apply { gravity = Gravity.CENTER; setPadding(0, dp(12), 0, 0) })
        }
        // the last line stays above the gesture bar or taskbar
        ViewCompat.setOnApplyWindowInsetsListener(box) { v, insets ->
            v.setPadding(v.paddingLeft, v.paddingTop, v.paddingRight, dp(20) + insets.getInsets(WindowInsetsCompat.Type.systemBars()).bottom)
            insets
        }
        sheet.setContentView(box)
        (box.parent as? View)?.setBackgroundColor(Color.TRANSPARENT)
        // open all the way (sideways or on a tablet it would only peek, under the taskbar), and not wider than a
        // phone on a big screen
        sheet.behavior.apply {
            skipCollapsed = true
            state = com.google.android.material.bottomsheet.BottomSheetBehavior.STATE_EXPANDED
            maxWidth = dp(640)
        }
        sheet.show()
    }

    /** A past answer goes into the sum: on its own, or after an operator. */
    private fun useAnswer(v: Double) {
        val last = keys.lastOrNull()
        if (shownAnswer || keys.isEmpty() || !(last in Calc.OPERATORS || last?.endsWith("(") == true)) {
            keys.clear()
            shownAnswer = false
        }
        val add = Calc.keysFor(v)
        if (room(add.size)) keys.addAll(add)
        problem = null
        refresh()
    }
}
