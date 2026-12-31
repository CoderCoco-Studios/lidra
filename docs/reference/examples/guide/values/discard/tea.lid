goal Tea "Tell people what their tea costs."

module Tea for Tea

fn loud(terminal: Terminal) -> Int {
  terminal.print("working")
  7
}

fn main(terminal: Terminal) {
  const _ = loud(terminal)
  terminal.print("done")
}
