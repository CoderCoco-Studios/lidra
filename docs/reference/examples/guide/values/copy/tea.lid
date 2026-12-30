goal Tea "Tell people what their tea costs."

module Tea for Tea

fn main(terminal: Terminal) {
  var first = ["tea"]
  const second = first
  first = first.add("cake")
  terminal.print("{first.count} {second.count}")
}
