module MockOutside "Show a mock outside a test."

fn main(terminal: system.Terminal) {
  const clock = system.Clock.mock()
  terminal.print(clock.now().to_text())
}
