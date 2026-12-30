goal Tea "Tell people what their tea costs."

module Tea for Tea

fn apply(a: Int, b: Int, join: fn(Int, Int) -> Int) -> Int { join(a, b) }

fn main(terminal: Terminal) {
  const sum = apply(
    a: 1,
    b: 2,
    join: fn(a, b) { a + b },
  )
  terminal.print("{sum}")
}
