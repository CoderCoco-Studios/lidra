goal Stock "Show what is in stock."

module Stock for Stock

import read_stock from python "stock.py" for Stock
  access Files

fn main(terminal: Terminal) {
  match read_stock("stock.txt") {
    PythonError(name, said) => terminal.print("{name}: {said}")
    stock => terminal.print(stock)
  }
}
