// What shop.jar was compiled from, with Kotlin 2.2.0. How it was made is in README.md.
package org.shop

class Order(val item: String, val count: Int = 1, orderNote: String = "$count of $item") {
    val note: String = orderNote

    fun priced(each: Double, off: Double = 0.0, tax: Double = each / 10): String = "$note for ${count * (each - off + tax)}"

    fun lines(before: String = "- ", vararg more: String): String {
        var all = before + note
        for (one in more) all = "$all, $before$one"
        return all
    }

    fun show(loud: Boolean = false, text: String): String = if (loud) "$text!" else text

    fun show(count: Int, times: Int = 2): String = "${count * times}"

    companion object {
        fun of(text: String, times: Int = 2): Order = Order(text, times)
    }
}

fun greet(name: String, hello: String = "hello", marks: Int = name.length): String = "$hello $name $marks"

fun Order.sent(to: String = "home"): String = "$note to $to"

interface Paints {
    fun paint(color: String = "red", coats: Int = 1): String
}

open class Wall(val name: String = "wall") : Paints {
    override fun paint(color: String, coats: Int): String = "$name $color $coats"
}

class Fence : Wall("fence") {
    override fun paint(color: String, coats: Int): String = "tall " + super.paint(color, coats)
}

class Wide @JvmOverloads constructor(val a: Int = 1, val b: Int = 2) {
    fun sum(
        a01: Int = 1, a02: Int = 1, a03: Int = 1, a04: Int = 1, a05: Int = 1, a06: Int = 1, a07: Int = 1, a08: Int = 1, a09: Int = 1, a10: Int = 1,
        a11: Int = 1, a12: Int = 1, a13: Int = 1, a14: Int = 1, a15: Int = 1, a16: Int = 1, a17: Int = 1, a18: Int = 1, a19: Int = 1, a20: Int = 1,
        a21: Int = 1, a22: Int = 1, a23: Int = 1, a24: Int = 1, a25: Int = 1, a26: Int = 1, a27: Int = 1, a28: Int = 1, a29: Int = 1, a30: Int = 1,
        a31: Int = 1, a32: Int = 1, a33: Int = 1, a34: Int = a33 * 2,
    ): Int = a + b + a01 + a02 + a03 + a04 + a05 + a06 + a07 + a08 + a09 + a10 + a11 + a12 + a13 + a14 + a15 + a16 + a17 + a18 + a19 + a20 +
        a21 + a22 + a23 + a24 + a25 + a26 + a27 + a28 + a29 + a30 + a31 + a32 + a33 + a34
}
