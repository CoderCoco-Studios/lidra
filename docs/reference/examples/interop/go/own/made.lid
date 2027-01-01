module Made "Keep count of what is on a shelf."

import Shelf from go "stock.go"

fn main(terminal: Terminal) fails GoError {
  const shelf = try Shelf.new(label: "Spices")
  terminal.print(try shelf.label())
  const plain = try Shelf.new()
  terminal.print("[{try plain.label()}]")
}
