module Tea "Tell people what their tea costs."

fn main(terminal: system.Terminal) {
  const tea = 2.50
  if tea > 1 {
    const tea = 3
    terminal.print("{tea}")
  }
}
