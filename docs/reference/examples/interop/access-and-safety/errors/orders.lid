module Orders "Reserve what a customer orders, and say so when the stock runs out."

import reserve, count, shut_down from js "./stock.js"
  access none

fn run(terminal: system.Terminal) fails JSError {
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

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    JSError as problem => system.exit(1, saying: problem.message)
  }
}
