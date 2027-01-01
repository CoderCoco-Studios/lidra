module WrongFold "Show a mistake that the checker refuses."

fn main(terminal: system.Terminal) {
  const total = [1, 2, 3].reduce(fn(sum, n) { sum + n })
  terminal.print("{total}")
}
