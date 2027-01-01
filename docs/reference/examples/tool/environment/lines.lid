module Lines "Print two lines with a wait between them."

fn main(terminal: system.Terminal, clock: system.Clock) {
  terminal.print("first")
  clock.wait(2.seconds)
  terminal.print("second")
}
