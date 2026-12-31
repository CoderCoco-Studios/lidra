goal X "Try things."

module X for X

error Bad "Bad."

fn half(n: Int) -> Int fails Bad { if n < 0 { fail Bad } else { n } }

fn next(n: Int) -> Int fails Bad { 1 + try half(n) }
