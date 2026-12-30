goal WrongRange "Show a mistake that the checker refuses."

module WrongRange for WrongRange

fn main(terminal: Terminal) {
  const numbers = (1 to 5).map(fn(n) { n * 2 })
  terminal.print("{numbers.count}")
}
