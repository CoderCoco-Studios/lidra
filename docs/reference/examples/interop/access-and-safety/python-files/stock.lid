module Stock "Show what is in stock."

import read_stock from python "stock.py"
  access Files

fn main(terminal: system.Terminal) {
  match read_stock("stock.txt") {
    PythonError(name, said) => terminal.print("{name}: {said}")
    stock => terminal.print(stock)
  }
}
