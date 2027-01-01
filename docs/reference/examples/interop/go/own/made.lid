module Made "Keep count of what is on a shelf."

import Shelf from go "stock.go"

fn run(terminal: system.Terminal) fails GoError {
  const shelf = try Shelf.new(label: "Spices")
  terminal.print(try shelf.label())
  const plain = try Shelf.new()
  terminal.print("[{try plain.label()}]")
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    GoError as problem => system.exit(1, saying: problem.message)
  }
}
