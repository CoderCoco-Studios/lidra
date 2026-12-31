goal Facts "State what each function of the number types gives."

module Facts for Facts

type Price: Decimal

test 7 / 2 == 3.5
test 6 / 3 == 2
test 1 / 8 == 0.125
test 2 / 3 == 0.6666666666666666666666666666666667
test 0.1 + 0.2 == 0.3
test 2.50 == 2.5
test 1 == 1.0
test 2 < 2.5
test 0x1F == 31
test 0b1010 == 10
test 1_000_000 == 1000000
test 1.5e3 == 1500
test 2e-3 == 0.002

test 7.quotient(2) == 3
test (-7).quotient(2) == -3
test 7.5.quotient(2) == 3
test (-7.5).quotient(2) == -3
test 7.quotient(0) fails DivideByZero

test 7.remainder(2) == 1
test (-7).remainder(2) == -1
test 7.remainder(-2) == 1
test 7.5.remainder(2) == 1.5
test 7.remainder(0) fails DivideByZero

test 2.power(10) == 1024
test 2.power(0) == 1
test (-2).power(3) == -8
test 10.power(18) == 1000000000000000000

test 12.bit_and(10) == 8
test 12.bit_or(10) == 14
test 12.bit_xor(10) == 6
test 12.bit_not() == -13
test 0.bit_not() == -1
test 1.shift_left(4) == 16
test 256.shift_right(4) == 16
test (-16).shift_right(2) == -4

test 9223372036854775807.plus(1) fails TooBig
test 2.plus(3) == 5
test (-9223372036854775807).minus(2) fails TooBig
test 5.minus(7) == -2
test 4611686018427387904.times(2) fails TooBig
test 6.times(7) == 42
test 2.5.plus(2.5) == 5
test 2.5.minus(3) == -0.5
test 2.5.times(2) == 5
test 9e6144.times(10) fails TooBig

test (-5).size() == 5
test 5.size() == 5
test (-2.5).size() == 2.5

test 15.within(low: 0, high: 10) == 10
test (-3).within(low: 0, high: 10) == 0
test 7.within(low: 0, high: 10) == 7
test 2.75.within(low: 0, high: 1) == 1

test 42.to_text() == "42"
test (-42).to_text() == "-42"
test 1234567.to_text(grouped: true) == "1,234,567"
test (-1234567).to_text(grouped: true) == "-1,234,567"
test 7.to_text(places: 2) == "7.00"
test 255.to_text(base: 16) == "ff"
test 255.to_text(base: 2) == "11111111"
test (-255).to_text(base: 36) == "-73"

test Int.read(text: "ff", base: 16) == 255
test Int.read(text: "FF", base: 16) == 255
test Int.read(text: " 101 ", base: 2) == 5
test Int.read(text: "-zz", base: 36) == -1295
test Int.read(text: "102", base: 2) fails NotANumber("102")
test Int.read(text: "0xff", base: 16) fails NotANumber("0xff")

test Int("42") == 42
test Int(" -5 ") == -5
test Int("+5") fails NotANumber("+5")
test Int("4.0") fails NotANumber("4.0")
test Int("1_000") fails NotANumber("1_000")
test Int("") fails NotANumber("")
test Int(" 12abc ") fails NotANumber("12abc")
test Int("9223372036854775808") fails NotANumber("9223372036854775808")

test Decimal("2.50") == 2.5
test Decimal(" -5 ") == -5
test Decimal(".5") == 0.5
test Decimal("5.") == 5
test Decimal("1e3") fails NotANumber("1e3")
test Decimal("1,5") fails NotANumber("1,5")
test Decimal("") fails NotANumber("")

test 2.345.round(2) == 2.34
test 2.355.round(2) == 2.36
test 2.5.round(0) == 2
test 3.5.round(0) == 4
test (-2.5).round(0) == -2
test 1250.round(-2) == 1200
test 1350.round(-2) == 1400

test 1234.5.to_text(places: 2, grouped: true) == "1,234.50"
test 2.345.to_text(places: 2) == "2.34"
test 2.355.to_text(places: 2) == "2.36"
test 2.5.to_text(places: 0) == "2"
test 3.5.to_text(places: 0) == "4"
test (-0.004).to_text(places: 2) == "0.00"
test 7.to_text(places: 3) == "7.000"

test 2.7.floor() == 2
test (-2.7).floor() == -3
test 5.floor() == 5
test 2.2.ceiling() == 3
test (-2.2).ceiling() == -2

test 2.99.whole() == 2
test (-2.99).whole() == -2
test 1e30.whole() fails TooBig

test 16.0.sqrt() == 4
test 0.25.sqrt() == 0.5
test 2.sqrt() == 1.414213562373095048801688724209698

test 90.seconds == 1.5.minutes
test 1.hours == 3600.seconds
test 250.milliseconds == 0.25.seconds

test Float(2.5).round(0).near(other: 2, within: 0.001)
test Float(3.5).round(0).near(other: 4, within: 0.001)
test Float(2.675).round(2).near(other: 2.67, within: 0.0001)
test Float(2.5).to_text(places: 3) == "2.500"
test Float(1234567.891).to_text(places: 1, grouped: true) == "1,234,567.9"
test Float(2.7).floor().near(other: 2, within: 0.001)
test Float(2.2).ceiling().near(other: 3, within: 0.001)
test Float(2.99).whole() == 2
test Float(-2.99).whole() == -2
test Float(1e300).whole() fails TooBig
test Float(-2.5).size().near(other: 2.5, within: 0.001)
test Float(7).within(low: 0, high: 1).near(other: 1, within: 0.001)
test Float(2).sqrt().near(other: 1.41421356, within: 0.00000001)
test Float(0).sin().near(other: 0, within: 0.001)
test Float(0).cos().near(other: 1, within: 0.001)
test Float(1).tan().near(other: 1.5574, within: 0.0001)
test Float(1).exp().near(other: 2.71828, within: 0.00001)
test Float(1).log().near(other: 0, within: 0.001)
test Float.angle(up: 1, across: 1).near(other: 0.785398, within: 0.000001)
test Float.angle(up: 1, across: -1).near(other: 2.356194, within: 0.000001)
test Float(0.1).near(other: 0.1000001, within: 0.001)
test not Float(1).near(other: 2, within: 0.5)

test least(a: 3, b: 5) == 3
test most(a: 3, b: 5) == 5
test most(a: 2.5, b: 2) == 2.5
test least(a: "pear", b: "apple") == "apple"

test Price(2.50).value * 2 == 5
test Price(1) < Price(2)
