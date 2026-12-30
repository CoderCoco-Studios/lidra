goal X "Try things."

module X for X

fn half(n: Int) -> Int fails DivideByZero { try n.quotient(0) }

test half(4) fails NotANumber
