module Forever "Never end, to show the limit."

fn main(terminal: system.Terminal) {
  terminal.print("started")
  var n = 0
  while true { n = 1 - n }
}
