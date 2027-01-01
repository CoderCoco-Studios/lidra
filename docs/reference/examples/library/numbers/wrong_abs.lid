module WrongAbs "Show a mistake that the checker refuses."

fn main(terminal: system.Terminal) {
  const n = -5
  terminal.print("{n.abs()}")
}
