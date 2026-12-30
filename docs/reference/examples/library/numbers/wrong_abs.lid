goal WrongAbs "Show a mistake that the checker refuses."

module WrongAbs for WrongAbs

fn main(terminal: Terminal) {
  const n = -5
  terminal.print("{n.abs()}")
}
