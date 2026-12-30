goal Tea "Tell people what their tea costs."

module Tea for Tea

fn apply(a: Int, b: Int, join: fn(left: Int, right: Int) -> Int) -> Int {
  join(left: a, right: b)
}

fn main(terminal: Terminal) {
  const difference = apply(
    a: 1,
    b: 2,
    join: fn(left, right) { left - right },
  )
  terminal.print("{difference}")
}
