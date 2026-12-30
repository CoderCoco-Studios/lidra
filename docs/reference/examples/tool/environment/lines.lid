goal Lines "Print two lines with a wait between them."

module Lines for Lines

fn main(terminal: Terminal, clock: Clock) {
  terminal.print("first")
  clock.wait(2.seconds)
  terminal.print("second")
}
