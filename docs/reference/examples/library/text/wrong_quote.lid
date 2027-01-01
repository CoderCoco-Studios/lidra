module WrongQuote "Show a mistake that the checker refuses."

fn main(terminal: Terminal) {
  const names = ["Mira", "Ann"]
  terminal.print("{names.join(", ")}")
}
