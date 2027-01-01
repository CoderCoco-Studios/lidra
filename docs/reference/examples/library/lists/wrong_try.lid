module WrongTry "Show a mistake that the checker refuses."

fn main(terminal: system.Terminal) {
  const numbers = ["1", "2"].map(fn(text) { Int(text) })
  terminal.print("{numbers.sum()}")
}
