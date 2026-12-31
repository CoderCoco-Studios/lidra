goal Parsed "Pass on the error of a function given to map."

module Parsed for Parsed

fn numbers(typed: List<Text>) -> List<Int> fails NotANumber {
  try typed.map(fn(text) { try Int(text) })
}
test numbers(["1", "2"]) == [1, 2]
test numbers(["1", "x", "y"]) fails NotANumber("x")

fn main(terminal: Terminal) {
  for typed in [["4", "5"], ["4", "five"]] {
    const line = match numbers(typed) {
      all => "{all.sum()}"
      NotANumber as problem => problem.message
    }
    terminal.print(line)
  }
}
