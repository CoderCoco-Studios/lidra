goal Par "Many tasks that each make texts."

module Par for Par

fn words(count: Int) -> Int {
  var counts: Map<Text, Int> = [:]
  for i in 0 until count {
    const word = "w{i.remainder(5000)}"
    counts[word] = (counts[word] else 0) + 1
  }
  counts.count
}

fn main(terminal: Terminal, clock: Clock) {
  const a = clock.now()
  const all = [1, 2, 3, 4].map_together(fn(n) { words(1500000 + n) })
  terminal.print("{all.count}")
  terminal.print("parallel {(clock.now() - a).in_seconds()}")
}
