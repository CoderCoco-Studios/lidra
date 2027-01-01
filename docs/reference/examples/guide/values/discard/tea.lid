module Tea "Tell people what their tea costs."

fn loud(terminal: system.Terminal) -> Int {
  terminal.print("working")
  7
}

fn main(terminal: system.Terminal) {
  const _ = loud(terminal)
  terminal.print("done")
}
