goal WrongQuote "Show a mistake that the checker refuses."

module WrongQuote for WrongQuote

fn main(terminal: Terminal) {
  const names = ["Mira", "Ann"]
  terminal.print("{names.join(", ")}")
}
