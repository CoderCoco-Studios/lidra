module WrongChain "Show a mistake that the checker refuses."

fn main(terminal: Terminal) {
  const n = 3
  if 1 < n < 5 { terminal.print("Between.") }
}
