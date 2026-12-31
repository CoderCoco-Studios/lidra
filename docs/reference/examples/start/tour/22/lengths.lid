goal Lengths "Measure several texts at once."

module Lengths for Lengths

fn measure(text: Text) -> Int { text.words().count }

fn main(terminal: Terminal) {
  const texts = ["one two", "three", "four five six"]
  const counts = texts.map_together(measure)
  terminal.print(counts.map(fn(count) { "{count}" }).join(", "))

  together {
    const first = measure("a b c d")
    const second = measure("e f")
  }
  terminal.print("{first + second}")
}
