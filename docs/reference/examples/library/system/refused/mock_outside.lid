module MockOutside "Show a mock outside a test."

fn main(terminal: Terminal) {
  const clock = Clock.mock()
  terminal.print(clock.now().to_text())
}
