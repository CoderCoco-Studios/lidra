module Tea "Tell people what their tea costs."

fn main(terminal: system.Terminal) {
  var first = ["tea"]
  const second = first
  first = first.add("cake")
  terminal.print("{first.count} {second.count}")
}
