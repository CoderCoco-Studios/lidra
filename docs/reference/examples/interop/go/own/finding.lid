module Finding "Keep count of what is on a shelf."

import new_shelf from go "stock.go"

fn run(terminal: system.Terminal) fails GoError {
  const shelf = try new_shelf("Teas")
  match try shelf.find("Mint") {
    Some(found) => terminal.print(try found.to_text())
    None => terminal.print("no Mint here")
  }
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    GoError as problem => system.exit(1, saying: problem.message)
  }
}
