module X "Try things."

fn half(n: Int) -> Int fails DivideByZero { try n.quotient(0) }

test half(4) fails NotANumber
