module Failing "Keep count of what is on a shelf."

import new_shelf, give_up from go "stock.go"
  error ErrSoldOut as NothingLeft

error NothingLeft "nothing is left"

fn main(terminal: system.Terminal) {
  match new_shelf("Teas") {
    NothingLeft => terminal.print("nothing is left")
    GoError(said) => terminal.print(said)
    shelf => {
      match shelf.take("Mint") {
        NothingLeft => terminal.print("nothing is left")
        GoError(name, said) => terminal.print("{name}: {said}")
        item => terminal.print(item.name)
      }
    }
  }
  match give_up("late") {
    NothingLeft => terminal.print("nothing is left")
    GoError(name, said) => terminal.print("{name}: {said}")
    number => terminal.print("{number}")
  }
}
