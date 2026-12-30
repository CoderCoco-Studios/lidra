goal WrongBranch "Show a mistake that the checker refuses."

module WrongBranch for WrongBranch

fn main(terminal: Terminal) {
  const prices = ["tea": 2.5]
  const shown = match prices["tea"] {
    Some(price) => "{price}"
  }
  terminal.print(shown)
}
