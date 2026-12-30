goal Tea "Tell people what their tea costs."

module Tea for Tea

fn double(n: Int) -> Int { n * 2 }

fn apply(n: Int, change: fn(Int) -> Int) -> Int { change(n) }

fn main(terminal: Terminal) {
  const add = 10
  const plus_ten = fn(n: Int) { n + add }
  const squared = apply(
    n: 4,
    change: fn(n) { n * n },
  )
  const doubled = [1, 2, 3].map(fn(n) { n * 2 })
  terminal.print("{apply(n: 4, change: double)}")
  terminal.print("{apply(n: 4, change: plus_ten)}")
  terminal.print("{squared}")
  terminal.print("{doubled.sum()}")
  terminal.print("{plus_ten(1)}")
}
