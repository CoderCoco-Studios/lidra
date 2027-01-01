module WrongBranch "Show a mistake that the checker refuses."

fn main(terminal: system.Terminal) {
  const prices = ["tea": 2.5]
  const shown = match prices["tea"] {
    Some(price) => "{price}"
  }
  terminal.print(shown)
}
