goal WrongFailing "Show a mistake that the checker refuses."

module WrongFailing for WrongFailing

fn main(terminal: Terminal) {
  const texts = ["10", "9"]
  const sorted = texts.sorted_by_each([rising(fn(text) { try Int(text) })])
  terminal.print(sorted.join(" "))
}
