goal Stock "Reserve what a customer orders."

module Stock for Stock

import reserve,
  read_stock,
  ask_supplier,
  shut_down from python "stock.py" for Stock

fn main(terminal: Terminal, clock: Clock) fails PythonError {
  terminal.print(try reserve("kettles"))
  terminal.print(try reserve(item: "kettles", amount: 2))

  match reserve(item: "kettles", amount: 5) {
    PythonError(library, name, said) => terminal.print(
      "{library} | {name} | {said}",
    )
    done => terminal.print(done)
  }

  match read_stock("stock.txt") {
    PythonError(said) => terminal.print(said)
    stock => terminal.print(stock)
  }

  const start = clock.now()
  const answers = try ["tea", "milk", "cups"].map_together(fn(item) {
    try ask_supplier(item)
  })
  terminal.print(answers.join(", "))
  terminal.print("{(clock.now() - start).whole_seconds()} second")

  match shut_down() {
    PythonError(said) => terminal.print(said)
    code => terminal.print("{code}")
  }
  terminal.print(try reserve("cups"))
}
