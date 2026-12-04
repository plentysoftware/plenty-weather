package org.plentysoftware.weather

import java.math.BigDecimal
import java.math.MathContext
import java.math.RoundingMode
import kotlin.math.PI
import kotlin.math.abs
import kotlin.math.acos
import kotlin.math.asin
import kotlin.math.atan
import kotlin.math.cos
import kotlin.math.exp
import kotlin.math.floor
import kotlin.math.ln
import kotlin.math.log10
import kotlin.math.pow
import kotlin.math.sin
import kotlin.math.sqrt
import kotlin.math.tan

/**
 * The sum being typed, as the keys pressed ("7", "×", "sin(", "π"...), so Delete takes back one key at a time,
 * and working it out.
 *
 * What it understands: + − × ÷, brackets (unclosed ones close themselves), % (on its own, a hundredth; after + or −,
 * that percentage of what came before, so 200 + 10% is 220), powers (^, ², ⁻¹), !, √, sin cos tan and their
 * inverses (in degrees or radians), ln, log, eˣ, 10ˣ, |x|, π, e, Ans (the last answer) and E (times ten to the).
 * Two things side by side multiply: 2π, 3(4), (1+2)(3+4).
 */
object Calc {
    const val ADD = "+"
    const val SUB = "−"
    const val MUL = "×"
    const val DIV = "÷"
    const val POW = "^"
    const val PCT = "%"
    const val FACT = "!"
    const val SQUARE = "²"
    const val INVERSE = "⁻¹"
    const val OPEN = "("
    const val CLOSE = ")"
    const val PI_KEY = "π"
    const val E_KEY = "e"
    const val ANS = "Ans"
    const val EXP = "E"
    const val RAND = "Rand"

    /** Functions, as their key reads; each opens a bracket. */
    val FUNCTIONS = listOf("sin(", "cos(", "tan(", "sin⁻¹(", "cos⁻¹(", "tan⁻¹(", "ln(", "log(", "√(", "abs(", "exp(")

    val OPERATORS = setOf(ADD, SUB, MUL, DIV, POW)

    /** The most keys a sum can have (typed or pasted): plenty for any real sum, and the screen stays quick. */
    const val MAX_KEYS = 300

    /** Significant digits an answer keeps: a double holds 15 exactly, the 16th and 17th are floating point noise. */
    private const val DIGITS = 15

    class Problem(val why: Why) : Exception(why.name)
    enum class Why { DIVIDE_BY_ZERO, NOT_A_NUMBER, TOO_BIG, INCOMPLETE }

    /**
     * Works out [keys]. [degrees]: angles in degrees. [ans]: the last answer. Throws [Problem].
     */
    fun evaluate(keys: List<String>, degrees: Boolean, ans: Double = 0.0, random: () -> Double = { Math.random() }): Double {
        val tokens = tokenize(keys, ans, random)
        if (tokens.isEmpty()) throw Problem(Why.INCOMPLETE)
        val p = Parser(tokens, degrees)
        val v = p.expression()
        if (p.pos < tokens.size) {
            // a stray ")": everything after it is ignored only if it's all closing brackets
            if (tokens.drop(p.pos).any { it != Tok.Sym(CLOSE) }) throw Problem(Why.INCOMPLETE)
        }
        if (v.isNaN()) throw Problem(Why.NOT_A_NUMBER)
        // rounding can carry the biggest number a double holds over the top, so check after it
        val r = tidy(v)
        if (r.isInfinite()) throw Problem(Why.TOO_BIG)
        return r
    }

    /** Rounds away floating point noise (0.1 + 0.2 is 0.3, sin 30° is 0.5), keeping 15 digits (123,456,789,012,345). */
    fun tidy(v: Double): Double {
        if (v == 0.0 || v.isNaN() || v.isInfinite()) return if (v == 0.0) 0.0 else v
        return BigDecimal(v).round(MathContext(DIGITS, RoundingMode.HALF_EVEN)).toDouble()
    }

    /**
     * [a] + [b], rounded to the 15 digits the bigger of the two has, so what's left after taking away is exact:
     * 1 − 0.9 − 0.1 is 0, not −2.8E−17 (adding can't make digits smaller than the numbers it started with).
     */
    fun plus(a: Double, b: Double): Double {
        val r = a + b
        val big = maxOf(abs(a), abs(b))
        if (r == 0.0 || big == 0.0 || r.isNaN() || r.isInfinite() || big.isInfinite()) return r
        // the bigger number's first digit, counted exactly (log10 of 999,999,999,999,999 rounds up to 15)
        val b = BigDecimal(big)
        val place = DIGITS - 1 - (b.precision() - b.scale() - 1)
        return BigDecimal(r).setScale(place, RoundingMode.HALF_EVEN).toDouble().let { if (it == 0.0) 0.0 else it }
    }

    /** Is the sum complete enough to show its answer as you type (no operator hanging off the end)? */
    fun looksFinished(keys: List<String>): Boolean {
        val last = keys.lastOrNull() ?: return false
        return last !in OPERATORS && last != EXP && !last.endsWith("(") &&
            keys.any { it in OPERATORS || it.endsWith("(") || it in setOf(PCT, FACT, SQUARE, INVERSE, PI_KEY, E_KEY, ANS, RAND) }
    }

    // ---------------------------------------------------------------- tokens

    sealed class Tok {
        data class Num(val v: Double) : Tok()
        data class Sym(val s: String) : Tok()
        data class Fn(val name: String) : Tok()
    }

    private fun tokenize(keys: List<String>, ans: Double, random: () -> Double): List<Tok> {
        val out = ArrayList<Tok>()
        val num = StringBuilder()
        var i = 0
        fun flush() {
            if (num.isEmpty()) return
            val s = num.toString()
            num.clear()
            val v = s.removeSuffix(".").ifEmpty { "0" }.let { if (it.startsWith(".")) "0$it" else it }.replace("E−", "E-")
            out.add(Tok.Num(v.toDoubleOrNull() ?: throw Problem(Why.INCOMPLETE)))
        }
        while (i < keys.size) {
            val k = keys[i]
            when {
                k.length == 1 && (k[0].isDigit() || k == ".") -> num.append(k)
                k == EXP && num.isNotEmpty() && !num.contains('E') -> {
                    num.append('E')
                    if (keys.getOrNull(i + 1) == SUB) { num.append('−'); i++ }
                    if (keys.getOrNull(i + 1)?.let { it.length == 1 && it[0].isDigit() } != true) throw Problem(Why.INCOMPLETE)
                }
                else -> {
                    flush()
                    when {
                        k == PI_KEY -> out.add(Tok.Num(PI))
                        k == E_KEY -> out.add(Tok.Num(Math.E))
                        k == ANS -> out.add(Tok.Num(ans))
                        k == RAND -> out.add(Tok.Num(random()))
                        k.endsWith("(") && k.length > 1 -> out.add(Tok.Fn(k.removeSuffix("(")))
                        else -> out.add(Tok.Sym(k))
                    }
                }
            }
            i++
        }
        flush()
        // two things side by side multiply: 2π, 3(4), )(, 2sin(30)
        val joined = ArrayList<Tok>()
        for (t in out) {
            val prev = joined.lastOrNull()
            val prevEnds = prev is Tok.Num || prev == Tok.Sym(CLOSE) || prev in listOf(Tok.Sym(PCT), Tok.Sym(FACT), Tok.Sym(SQUARE), Tok.Sym(INVERSE))
            val startsValue = t is Tok.Num || t is Tok.Fn || t == Tok.Sym(OPEN)
            if (prevEnds && startsValue) joined.add(Tok.Sym(MUL))
            joined.add(t)
        }
        return joined
    }

    // ---------------------------------------------------------------- parsing

    private class Parser(val t: List<Tok>, val degrees: Boolean) {
        var pos = 0
        private fun peek() = t.getOrNull(pos)
        private fun isSym(s: String) = peek() == Tok.Sym(s)

        fun expression(): Double {
            var left = term()
            while (isSym(ADD) || isSym(SUB)) {
                val plus = isSym(ADD)
                pos++
                val start = pos
                var right = term()
                // 200 + 10% is 220: a percentage after + or − is of what came before
                if (t.getOrNull(pos - 1) == Tok.Sym(PCT) && pos - 1 > start && onlyPercentTerm(start)) right = left * right
                left = plus(left, if (plus) right else -right)
            }
            return left
        }

        /** The term just read ended with % and had no × or ÷ of its own (10%, not 2 × 10%). */
        private fun onlyPercentTerm(start: Int): Boolean = (start until pos).none { t[it] == Tok.Sym(MUL) || t[it] == Tok.Sym(DIV) }

        fun term(): Double {
            var left = unary()
            while (isSym(MUL) || isSym(DIV)) {
                val times = isSym(MUL)
                pos++
                val right = unary()
                left = if (times) left * right else {
                    if (right == 0.0) throw Problem(Why.DIVIDE_BY_ZERO)
                    left / right
                }
            }
            return left
        }

        fun unary(): Double = when {
            isSym(SUB) -> { pos++; -unary() }
            isSym(ADD) -> { pos++; unary() }
            else -> power()
        }

        fun power(): Double {
            val base = postfix()
            if (isSym(POW)) {
                pos++
                if (peek() == null) throw Problem(Why.INCOMPLETE)
                val e = unary()
                // 0 to a minus power is 1 ÷ 0
                if (base == 0.0 && e < 0) throw Problem(Why.DIVIDE_BY_ZERO)
                return base.pow(e)
            }
            return base
        }

        fun postfix(): Double {
            var v = primary()
            while (true) {
                v = when {
                    isSym(FACT) -> { pos++; factorial(v) }
                    isSym(PCT) -> { pos++; v / 100 }
                    isSym(SQUARE) -> { pos++; v * v }
                    isSym(INVERSE) -> {
                        pos++
                        if (v == 0.0) throw Problem(Why.DIVIDE_BY_ZERO)
                        1 / v
                    }
                    else -> return v
                }
            }
        }

        fun primary(): Double {
            val tok = peek() ?: throw Problem(Why.INCOMPLETE)
            pos++
            return when (tok) {
                is Tok.Num -> tok.v
                is Tok.Fn -> {
                    val inner = if (peek() == null) throw Problem(Why.INCOMPLETE) else expression()
                    if (isSym(CLOSE)) pos++
                    apply(tok.name, inner)
                }
                is Tok.Sym -> when (tok.s) {
                    OPEN -> {
                        val v = expression()
                        if (isSym(CLOSE)) pos++
                        v
                    }
                    else -> throw Problem(Why.INCOMPLETE)
                }
            }
        }

        private fun toRad(v: Double) = if (degrees) v * PI / 180 else v
        private fun fromRad(v: Double) = if (degrees) v * 180 / PI else v

        fun apply(name: String, v: Double): Double = when (name) {
            "sin" -> exactTrig(v) { sin(toRad(it)) }
            "cos" -> exactTrig(v) { cos(toRad(it)) }
            "tan" -> {
                // tan 90° has no answer
                if (degrees && abs((v - 90) % 180) < 1e-12) throw Problem(Why.NOT_A_NUMBER)
                exactTrig(v) { tan(toRad(it)) }
            }
            "sin⁻¹" -> { if (abs(v) > 1) throw Problem(Why.NOT_A_NUMBER); fromRad(asin(v)) }
            "cos⁻¹" -> { if (abs(v) > 1) throw Problem(Why.NOT_A_NUMBER); fromRad(acos(v)) }
            "tan⁻¹" -> fromRad(atan(v))
            "ln" -> { if (v <= 0) throw Problem(Why.NOT_A_NUMBER); ln(v) }
            "log" -> { if (v <= 0) throw Problem(Why.NOT_A_NUMBER); log10(v) }
            "√" -> { if (v < 0) throw Problem(Why.NOT_A_NUMBER); sqrt(v) }
            "abs" -> abs(v)
            "exp" -> exp(v)
            else -> throw Problem(Why.INCOMPLETE)
        }

        /** sin 180° is 0, not 1.2e-16. */
        private inline fun exactTrig(v: Double, f: (Double) -> Double): Double {
            val r = f(v)
            return if (abs(r) < 1e-12) 0.0 else r
        }

        fun factorial(v: Double): Double {
            if (v < 0 || v != floor(v)) throw Problem(Why.NOT_A_NUMBER)
            if (v > 170) throw Problem(Why.TOO_BIG)
            var r = 1.0
            var i = 2
            while (i <= v) { r *= i; i++ }
            return r
        }
    }

    // ---------------------------------------------------------------- showing numbers

    /**
     * [v] for the screen: grouped thousands (1,284), up to [places] decimal places (null: as many as it needs, up
     * to 10), and very big or very small numbers as 1.5E20.
     */
    fun format(v: Double, places: Int? = null, group: Boolean = true): String {
        if (v == 0.0 || v.isNaN()) return "0"
        if (v.isInfinite()) return if (v > 0) "∞" else "−∞"
        val a = abs(v)
        if (a >= 1e15 || a < 1e-9) {
            val s = BigDecimal.valueOf(v).round(MathContext(10, RoundingMode.HALF_UP)).let { "%.9E".format(java.util.Locale.US, it) }
            // 1.500000000E+20 -> 1.5E20
            val (m, e) = s.split("E")
            val mant = m.trimEnd('0').trimEnd('.')
            val exp = e.removePrefix("+").trimStart('0').ifEmpty { "0" }.let { if (it.startsWith("-")) "−" + it.drop(1).trimStart('0') else it }
            return (if (v < 0) "−" else "") + mant.removePrefix("-") + "E" + exp
        }
        // rounded the way people do it (2.5 to no places is 3), from the number as it reads (shortest form), so
        // 1.005 to 2 places is 1.01 like on paper, not 1.00 from the double just under it
        val bd = BigDecimal.valueOf(v).setScale(places ?: 10, RoundingMode.HALF_UP).let { if (places == null) it.stripTrailingZeros() else it }
        val plain = bd.abs().toPlainString()
        val whole = plain.substringBefore('.')
        val frac = if (plain.contains('.')) plain.substringAfter('.') else ""
        val grouped = if (group) whole.reversed().chunked(3).joinToString(",").reversed() else whole
        return (if (bd.signum() < 0) "−" else "") + grouped + (if (frac.isNotEmpty()) ".$frac" else "")
    }

    /**
     * The keys for a number (an answer used again): "−12.5" as ["−", "1", "2", ".", "5"], 1.5E20 with E. Its shortest
     * form, every digit kept: 0.3 is "0.3" (not the 0.29999999999999998889… the double really holds), and
     * 1.234567890123E20 keeps all its digits.
     */
    fun keysFor(v: Double): List<String> {
        if (v == 0.0 || v.isNaN() || v.isInfinite()) return listOf("0")
        val bd = BigDecimal.valueOf(v).stripTrailingZeros()
        val s = if (abs(v) >= 1e15 || abs(v) < 1e-9) {
            val digits = bd.unscaledValue().abs().toString()
            val exp = digits.length - 1 - bd.scale()
            digits.take(1) + (if (digits.length > 1) "." + digits.drop(1) else "") + "E" + exp
        } else bd.abs().toPlainString()
        return (if (v < 0) listOf(SUB) else emptyList()) + s.map { if (it == '-') SUB else it.toString() }
    }

    // ---------------------------------------------------------------- pasting

    sealed class Pasted {
        class Keys(val keys: List<String>) : Pasted()
        object TooLong : Pasted()
        object NotASum : Pasted()
    }

    /** Pasted text this long isn't a sum (and isn't worth reading through). */
    const val MAX_PASTE = 1000

    private val WORDS = listOf(
        "sin⁻¹(" to "sin⁻¹(", "cos⁻¹(" to "cos⁻¹(", "tan⁻¹(" to "tan⁻¹(",
        "asin(" to "sin⁻¹(", "acos(" to "cos⁻¹(", "atan(" to "tan⁻¹(",
        "sin(" to "sin(", "cos(" to "cos(", "tan(" to "tan(", "ln(" to "ln(", "log(" to "log(",
        "sqrt(" to "√(", "√(" to "√(", "abs(" to "abs(", "exp(" to "exp(", "pi" to PI_KEY, "ans" to ANS,
    )

    /**
     * Copied text as keys: a number ("$1,284.50", "−12", "1.5e-3") or a sum ("(2+3)*4", "200 + 10%", "2×π").
     * Spaces, thousands commas, currency signs and an "=" at either end are left out; anything else that isn't
     * part of a sum (letters, emoji, a second line of words) means it isn't one.
     */
    fun fromText(raw: CharSequence?): Pasted {
        if (raw == null) return Pasted.NotASum
        if (raw.length > MAX_PASTE) return Pasted.TooLong
        val s = buildString {
            for (c in raw) {
                val type = Character.getType(c)
                if (Character.isWhitespace(c) || Character.isSpaceChar(c) || type == Character.FORMAT.toInt() || type == Character.CURRENCY_SYMBOL.toInt()) continue
                append(c)
            }
        }.trim('=')
        if (s.isEmpty()) return Pasted.NotASum
        val out = ArrayList<String>()
        fun isDigitKey(k: String?) = k != null && k.length == 1 && (k[0].isDigit() || k == ".")
        var i = 0
        var closeAfterNumber = false
        while (i < s.length) {
            val c = s[i]
            val lower = s.substring(i).lowercase()
            val word = WORDS.firstOrNull { lower.startsWith(it.first) }
            when {
                c in '0'..'9' -> out.add(c.toString())
                c == '.' -> {
                    // 1.2.3 is a version number or a date, not a sum
                    if (out.takeLastWhile(::isDigitKey).contains(".")) return Pasted.NotASum
                    out.add(".")
                }
                c == ',' -> {
                    // 1,284 (thousands) is left out; 1,5 is a decimal point; anything else isn't a sum
                    val before = s.getOrNull(i - 1)?.isDigit() == true
                    val run = s.drop(i + 1).takeWhile { it.isDigit() }.length
                    when {
                        before && run == 3 -> {}
                        before && run > 0 && !out.takeLastWhile(::isDigitKey).contains(".") -> out.add(".")
                        else -> return Pasted.NotASum
                    }
                }
                (c == 'e' || c == 'E') && isDigitKey(out.lastOrNull()) && s.getOrNull(i + 1).let { n ->
                    n != null && (n.isDigit() || ((n == '-' || n == '+' || n == '−') && s.getOrNull(i + 2)?.isDigit() == true))
                } -> {
                    out.add(EXP)
                    val n = s[i + 1]
                    if (n == '-' || n == '−') out.add(SUB)
                    if (!n.isDigit()) i++
                }
                word != null -> {
                    out.add(word.second)
                    i += word.first.length
                    continue
                }
                c == '√' -> {
                    // √9 is √(9): the bracket closes after the number
                    out.add("√(")
                    closeAfterNumber = true
                    i++
                    continue
                }
                c == '+' -> out.add(ADD)
                c == '-' || c == '−' || c == '–' || c == '—' -> out.add(SUB)
                c == '*' || c == '×' || c == 'x' || c == 'X' || c == '·' || c == '∙' -> out.add(MUL)
                c == '/' || c == '÷' || c == '∕' -> out.add(DIV)
                c == '^' -> out.add(POW)
                c == '%' -> out.add(PCT)
                c == '!' -> out.add(FACT)
                c == '²' -> out.add(SQUARE)
                c == '(' || c == '[' -> out.add(OPEN)
                c == ')' || c == ']' -> out.add(CLOSE)
                c == 'π' -> out.add(PI_KEY)
                c == 'e' -> out.add(E_KEY)
                else -> return Pasted.NotASum
            }
            i++
            if (closeAfterNumber && (isDigitKey(out.lastOrNull()) || out.lastOrNull() == PI_KEY || out.lastOrNull() == E_KEY) && !(s.getOrNull(i)?.let { it.isDigit() || it == '.' || it == ',' } ?: false)) {
                out.add(CLOSE)
                closeAfterNumber = false
            }
            if (out.size > MAX_KEYS) return Pasted.TooLong
        }
        if (out.none { isDigitKey(it) && it != "." || it in setOf(PI_KEY, E_KEY, ANS) }) return Pasted.NotASum
        return Pasted.Keys(out)
    }

    /** How the keys read on screen: "sin(30)+2" with spaces round the operators. */
    fun show(keys: List<String>, group: Boolean = true): String {
        val sb = StringBuilder()
        val digits = StringBuilder()
        fun flush() {
            if (digits.isEmpty()) return
            val s = digits.toString()
            digits.clear()
            if (!group) { sb.append(s); return }
            val whole = s.substringBefore('.')
            val rest = if (s.contains('.')) "." + s.substringAfter('.') else ""
            sb.append(if (whole.length > 3 && !whole.contains('E')) whole.reversed().chunked(3).joinToString(",").reversed() else whole).append(rest)
        }
        keys.forEachIndexed { i, k ->
            if (k.length == 1 && (k[0].isDigit() || k == ".")) { digits.append(k); return@forEachIndexed }
            flush()
            val unaryMinus = k == SUB && (i == 0 || keys[i - 1] in OPERATORS || keys[i - 1].endsWith("(") || keys[i - 1] == EXP)
            when {
                k in setOf(ADD, MUL, DIV) || (k == SUB && !unaryMinus) -> sb.append(' ').append(k).append(' ')
                else -> sb.append(k)
            }
        }
        flush()
        return sb.toString().trim()
    }
}
