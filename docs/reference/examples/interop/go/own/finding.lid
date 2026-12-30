goal Shop "Keep count of what is on a shelf."

module Finding for Shop

import new_shelf from go "stock.go" for Shop

fn main(terminal: Terminal) fails GoError {
  const shelf = try new_shelf("Teas")
  match try shelf.find("Mint") {
    Some(found) => terminal.print(try found.to_text())
    None => terminal.print("no Mint here")
  }
}
