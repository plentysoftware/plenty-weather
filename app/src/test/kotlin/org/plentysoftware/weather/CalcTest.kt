package org.plentysoftware.weather

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Assert.fail
import org.junit.Test

class CalcTest {
    /** "12+3" as keys: each character a key, except words in braces: "{sin(}30". */
    private fun keys(s: String): List<String> {
        val out = ArrayList<String>()
        var i = 0
        while (i < s.length) {
            if (s[i] == '{') {
                val end = s.indexOf('}', i)
                out.add(s.substring(i + 1, end))
                i = end + 1
            } else {
                out.add(s[i].toString())
                i++
            }
        }
        return out
    }

    private fun calc(s: String, degrees: Boolean = true, ans: Double = 0.0) = Calc.evaluate(keys(s), degrees, ans) { 0.5 }

    private fun problem(s: String, why: Calc.Why) {
        try {
            calc(s)
            fail("$s should not work out")
        } catch (e: Calc.Problem) {
            assertEquals(s, why, e.why)
        }
    }

    @Test fun basics() {
        assertEquals(15408.0, calc("1284×12"), 0.0)
        assertEquals(128.0, calc("640÷5"), 0.0)
        assertEquals(7.0, calc("1+2×3"), 0.0)
        assertEquals(9.0, calc("(1+2)×3"), 0.0)
        assertEquals(-3.0, calc("−3"), 0.0)
        assertEquals(5.0, calc("2−−3"), 0.0)
        assertEquals(0.3, calc("0.1+0.2"), 0.0)
        assertEquals(0.5, calc(".5"), 0.0)
    }

    @Test fun bracketsCloseThemselves() {
        assertEquals(3.0, calc("(1+2×(1+0"), 0.0)
        assertEquals(3.0, calc("(1+2"), 0.0)
    }

    @Test fun sideBySideMultiplies() {
        assertEquals(Math.PI * 2, calc("2{π}"), 1e-12)
        assertEquals(12.0, calc("3(4)"), 0.0)
        assertEquals(21.0, calc("(1+2)(3+4)"), 0.0)
        assertEquals(1.0, calc("2{sin(}30)"), 1e-12)
    }

    @Test fun percentages() {
        assertEquals(0.1, calc("10%"), 0.0)
        assertEquals(220.0, calc("200+10%"), 1e-9)
        assertEquals(180.0, calc("200−10%"), 1e-9)
        assertEquals(20.0, calc("200×10%"), 1e-9)
        assertEquals(9.6, calc("15%×64"), 1e-9)
    }

    @Test fun scientific() {
        assertEquals(0.5, calc("{sin(}30)"), 0.0)
        assertEquals(0.0, calc("{sin(}180)"), 0.0)
        assertEquals(4.5, calc("{sin(}30)+{√(}16)"), 0.0)
        assertEquals(30.0, calc("{sin⁻¹(}0.5)"), 1e-9)
        assertEquals(1.0, calc("{sin(}{π}÷2)", degrees = false), 1e-12)
        assertEquals(2.0, calc("{log(}100)"), 0.0)
        assertEquals(1.0, calc("{ln(}{e})"), 1e-12)
        assertEquals(1024.0, calc("2^10"), 0.0)
        assertEquals(512.0, calc("2^3^2"), 0.0)
        assertEquals(25.0, calc("5{²}"), 0.0)
        assertEquals(0.25, calc("4{⁻¹}"), 0.0)
        assertEquals(120.0, calc("5!"), 0.0)
        assertEquals(7.0, calc("{abs(}−7)"), 0.0)
        assertEquals(1000.0, calc("10^3"), 0.0)
        assertEquals(1.5e20, calc("1.5E20"), 0.0)
        assertEquals(2.5e-3, calc("2.5E−3"), 1e-18)
        assertEquals(42.0, calc("{Ans}", ans = 42.0), 0.0)
        assertEquals(1.0, calc("2{Rand}"), 0.0)
    }

    @Test fun problems() {
        problem("1÷0", Calc.Why.DIVIDE_BY_ZERO)
        problem("{√(}−4)", Calc.Why.NOT_A_NUMBER)
        problem("{ln(}0)", Calc.Why.NOT_A_NUMBER)
        problem("{tan(}90)", Calc.Why.NOT_A_NUMBER)
        problem("2.5!", Calc.Why.NOT_A_NUMBER)
        problem("1+", Calc.Why.INCOMPLETE)
        problem("×2", Calc.Why.INCOMPLETE)
        problem("200!", Calc.Why.TOO_BIG)
    }

    @Test fun showingNumbers() {
        assertEquals("15,408", Calc.format(15408.0))
        assertEquals("15408", Calc.format(15408.0, group = false))
        assertEquals("−1,234.5", Calc.format(-1234.5))
        assertEquals("0.3333333333", Calc.format(1.0 / 3))
        assertEquals("3.33", Calc.format(10.0 / 3, places = 2))
        assertEquals("1.5E20", Calc.format(1.5e20))
        assertEquals("2.5E−12", Calc.format(2.5e-12))
        assertEquals("0", Calc.format(0.0))
    }

    @Test fun showingKeys() {
        assertEquals("1,284 × 12", Calc.show(keys("1284×12")))
        assertEquals("sin(30) + √(16)", Calc.show(keys("{sin(}30)+{√(}16)")))
        assertEquals("−3 × −2", Calc.show(keys("−3×−2")))
    }

    @Test fun answerAsKeys() {
        assertEquals(listOf("−", "1", "2", ".", "5"), Calc.keysFor(-12.5))
        assertEquals(-12.5, Calc.evaluate(Calc.keysFor(-12.5), true), 0.0)
    }

    @Test fun finished() {
        assertTrue(Calc.looksFinished(keys("1+2")))
        assertFalse(Calc.looksFinished(keys("1+")))
        assertFalse(Calc.looksFinished(keys("12")))
        assertTrue(Calc.looksFinished(keys("{sin(}30")))
    }
    @Test fun noFloatingPointNoise() {
        // taking away is exact to the digits shown
        assertEquals(0.0, calc("1−0.9−0.1"), 0.0)
        assertEquals(0.0, calc("0.1+0.2−0.3"), 0.0)
        assertEquals(0.01, calc("100−99.99"), 0.0)
        assertEquals(3.3, calc("1.1+2.2"), 0.0)
        assertEquals(1.21, calc("1.1×1.1"), 0.0)
    }

    @Test fun fifteenDigitsKept() {
        assertEquals(123456789012345.0, calc("123456789012345+0"), 0.0)
        assertEquals("123,456,789,012,345", Calc.format(calc("123456789012345")))
        assertEquals("999,999,999,999,999", Calc.format(calc("999999999999999+0")))
        assertEquals("999,999,999,999,999", Calc.format(calc("999999999999998+1")))
    }

    @Test fun biggestAndSmallest() {
        problem("10^400", Calc.Why.TOO_BIG)
        problem("0^−1", Calc.Why.DIVIDE_BY_ZERO)
        // rounding the biggest double up would go past it
        problem("1.7976931348623157E308×1", Calc.Why.TOO_BIG)
        assertEquals(0.0, calc("10^−400"), 0.0)
        assertEquals("1E−10", Calc.format(1e-10))
        assertEquals("∞", Calc.format(Double.POSITIVE_INFINITY))
        assertEquals("0", Calc.format(Double.NaN))
    }

    @Test fun roundingTheWayPeopleDo() {
        assertEquals("3", Calc.format(2.5, places = 0))
        assertEquals("−3", Calc.format(-2.5, places = 0))
        assertEquals("1.01", Calc.format(1.005, places = 2))
        assertEquals("0.67", Calc.format(2.0 / 3, places = 2))
        assertEquals("2.00", Calc.format(2.0, places = 2))
    }

    @Test fun answersUsedAgainKeepTheirShortestForm() {
        // 0.1 + 0.2 = then + carries on from "0.3", not from 0.2999999999999999888977697537…
        assertEquals(listOf("0", ".", "3"), Calc.keysFor(calc("0.1+0.2")))
        assertEquals(listOf("1", "E", "2", "0"), Calc.keysFor(1e20))
        assertEquals("1.234567890123E20", Calc.keysFor(1.234567890123e20).joinToString(""))
        assertEquals("−2.5E−12", Calc.keysFor(-2.5e-12).joinToString(""))
        assertEquals("0.000000001", Calc.keysFor(1e-9).joinToString(""))
        assertEquals(listOf("0"), Calc.keysFor(0.0))
        for (v in listOf(0.3, 1.0 / 3, -7.0, 1e15, 1.234567890123e20, -2.5e-12, 123456789012345.0, 4.9e-324, 1e300)) {
            assertEquals(v.toString(), Calc.tidy(v), Calc.evaluate(Calc.keysFor(v), true), 0.0)
            assertTrue(v.toString(), Calc.keysFor(v).size <= 25)
        }
    }

    private fun pasted(s: String): String = when (val r = Calc.fromText(s)) {
        is Calc.Pasted.Keys -> r.keys.joinToString("")
        is Calc.Pasted.TooLong -> "too long"
        is Calc.Pasted.NotASum -> "not a sum"
    }

    @Test fun pasting() {
        assertEquals("1284.50", pasted("$1,284.50"))
        assertEquals("1284.50", pasted(" \u00A01 284.50\n"))
        assertEquals("−12", pasted("-12"))
        assertEquals("−12", pasted("–12"))
        assertEquals("1.5E−3", pasted("1.5e-3"))
        assertEquals("1.5E3", pasted("1.5E+3"))
        assertEquals("(2+3)×4", pasted("(2+3)*4"))
        assertEquals("2÷4", pasted("2/4"))
        assertEquals("200+10%", pasted("200 + 10%"))
        assertEquals("42", pasted("= 42 ="))
        assertEquals("1.5", pasted("1,5"))
        assertEquals("√(9)+1", pasted("√9+1"))
        assertEquals("√(16)", pasted("sqrt(16)"))
        assertEquals("sin⁻¹(0.5)", pasted("asin(0.5)"))
        assertEquals("π×2", pasted("PI*2"))
        assertEquals("1×2", pasted("1x2"))
        // hidden characters (right-to-left marks, zero-width spaces) are left out
        assertEquals("123", pasted("\u202E1\u200B23"))
        assertEquals(220.0, Calc.evaluate((Calc.fromText("200 + 10%") as Calc.Pasted.Keys).keys, true), 1e-9)
    }

    @Test fun pastingOddText() {
        for (s in listOf("", "   ", "hello", "x", "1,2,3", "1.2.3", "😀", "12 apples", "call 0400 000 000?", "<script>", "1;2", "\u0000", "%", "()"))
            assertEquals(s, "not a sum", pasted(s))
        assertEquals("too long", pasted("1".repeat(Calc.MAX_PASTE + 1)))
        assertEquals("too long", pasted("1+".repeat(200)))
        assertEquals("not a sum", Calc.fromText(null).let { if (it is Calc.Pasted.NotASum) "not a sum" else "?" })
        // a pasted sum that doesn't work out says why, it never crashes
        problem("1÷0", Calc.Why.DIVIDE_BY_ZERO)
        try {
            Calc.evaluate((Calc.fromText("((((") as? Calc.Pasted.Keys)?.keys ?: listOf("("), true)
            fail("(((( should not work out")
        } catch (_: Calc.Problem) {
        }
    }
}
