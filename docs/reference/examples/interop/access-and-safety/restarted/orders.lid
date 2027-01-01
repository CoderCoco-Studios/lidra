module Orders "Keep a basket through a crash of the library."

import Basket, shut_down from js "./stock.js"

fn run(terminal: system.Terminal) fails JSError {
  const basket = try Basket()
  const size = try basket.add("tea")
  terminal.print("{size} in the basket")
  match shut_down() {
    JSError(said) => terminal.print(said)
    text => terminal.print(text)
  }
  match basket.add("milk") {
    JSError(name, said) => terminal.print("{name}: {said}")
    more => terminal.print("{more} in the basket")
  }
  const fresh = try Basket()
  const again = try fresh.add("milk")
  terminal.print("{again} in a new basket")
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    JSError as problem => system.exit(1, saying: problem.message)
  }
}
