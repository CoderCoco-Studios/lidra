goal WrongTry "Show a mistake that the checker refuses."

module WrongTry for WrongTry

fn main(terminal: Terminal) {
  const numbers = ["1", "2"].map(fn(text) { Int(text) })
  terminal.print("{numbers.sum()}")
}
