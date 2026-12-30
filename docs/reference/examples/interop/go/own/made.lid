goal Shop "Keep count of what is on a shelf."

module Made for Shop

import Shelf from go "stock.go" for Shop

fn main(terminal: Terminal) fails GoError {
  const shelf = try Shelf.new(label: "Spices")
  terminal.print(try shelf.label())
  const plain = try Shelf.new()
  terminal.print("[{try plain.label()}]")
}
