module Numbers "Count."

export fn half(number: Int) -> Int { number.quotient(2) }
test half(9) == 4
