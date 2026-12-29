goal Bench "Time everyday work."

module Bench for Bench

fn numbers(count: Int) -> Int {
  var made: List<Int> = []
  for i in 0 until count { made = made.add((i * 7).remainder(1000)) }
  var sum = 0
  for n in made { sum += n }
  sum
}

fn words(count: Int) -> Int {
  var counts: Map<Text, Int> = [:]
  for i in 0 until count {
    const word = "w{i.remainder(5000)}"
    counts[word] = (counts[word] else 0) + 1
  }
  counts.count
}

fn money(count: Int) -> Decimal {
  var total: Decimal = 0
  for i in 0 until count { total += 0.07 * i }
  total
}

fn main(terminal: Terminal, clock: Clock) {
  const a = clock.now()
  const x = numbers(30000000)
  const b = clock.now()
  const y = words(6000000)
  const c = clock.now()
  const z = money(10000000)
  const d = clock.now()
  terminal.print("{x} {y} {z}")
  terminal.print("numbers {(b - a).in_seconds()}")
  terminal.print("words {(c - b).in_seconds()}")
  terminal.print("money {(d - c).in_seconds()}")
}
