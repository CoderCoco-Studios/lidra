module Shop "Keep count of what is on a shelf."

import new_shelf, Item, joined, split from go "stock.go"

fn run(terminal: system.Terminal) fails GoError {
  const shelf = try new_shelf("Teas")
  try shelf.put(Item(name: "Assam", count: 2))

  const assam = (try shelf.count("Assam")) else 0
  const mint = (try shelf.count("Mint")) else 0
  terminal.print("{assam} Assam, {mint} Mint")

  const taken = try shelf.take("Assam")
  terminal.print("took {taken.count} {taken.name}")

  try shelf.set_label("Black teas")
  terminal.print("{try shelf.label()}: {try shelf.to_text()}")

  terminal.print(try joined(between: ", ", words: ["a", "b", "c"]))
  const parts = try split("green tea")
  terminal.print("{parts.name} / {parts.rest}")
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    GoError as problem => system.exit(1, saying: problem.message)
  }
}
