goal WrongFold "Show a mistake that the checker refuses."

module WrongFold for WrongFold

fn main(terminal: Terminal) {
  const total = [1, 2, 3].reduce(fn(sum, n) { sum + n })
  terminal.print("{total}")
}
