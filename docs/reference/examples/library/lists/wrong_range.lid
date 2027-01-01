module WrongRange "Show a mistake that the checker refuses."

fn main(terminal: system.Terminal) {
  const numbers = (1 to 5).map(fn(n) { n * 2 })
  terminal.print("{numbers.count}")
}
