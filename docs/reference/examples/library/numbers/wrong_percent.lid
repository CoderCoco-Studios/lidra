module WrongPercent "Show a mistake that the checker refuses."

fn main(terminal: Terminal) {
  const left = 7 % 2
  terminal.print("{left}")
}
