goal A "A."

module A for A

const big = slow()

fn slow() -> Int {
  var n = 0
  while n < 20000000 { n += 1 }
  n
}

export fn a() -> Int { big }
