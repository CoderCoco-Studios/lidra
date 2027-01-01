module WrongTwo "Show a mistake that the checker refuses."

fn main(terminal: system.Terminal) {
  const odd = Set([1, 3])
  for place, n in odd { terminal.print("{place}: {n}") }
}
