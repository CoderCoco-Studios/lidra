goal Orders "Reserve what a customer orders, and say so when the stock runs out."

module Orders for Orders

import reserve, count, shut_down from js "./stock.js" for Orders
  access none

fn main(terminal: Terminal) fails JSError {
  terminal.print(try reserve(item: "kettles", amount: 2))
  match reserve(item: "kettles", amount: 5) {
    JSError(library, name, code, said) => terminal.print(
      "{library} | {name} | {code} | {said}",
    )
    done => terminal.print(done)
  }
  terminal.print("calls so far: {try count()}")
  match shut_down() {
    JSError(name, said) => terminal.print("{name}: {said}")
    text => terminal.print(text)
  }
  terminal.print("calls so far: {try count()}")
}
