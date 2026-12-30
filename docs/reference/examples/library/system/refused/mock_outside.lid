goal MockOutside "Show a mock outside a test."

module MockOutside for MockOutside

fn main(terminal: Terminal) {
  const clock = Clock.mock()
  terminal.print(clock.now().to_text())
}
