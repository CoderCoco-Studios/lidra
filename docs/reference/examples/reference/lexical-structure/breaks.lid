module Breaks "Show where a line may break."

fn main(terminal: system.Terminal) {
  const sum = 1 +
    2
  const words = [
    "one",
    "two",
  ]
  const count = words
    .map(fn(word) { word.uppercase() })
    .count
  const fits = (sum > 2
    and count == 2)
  terminal.print("{sum} {count}")
  if fits { terminal.print("fits") }
}
