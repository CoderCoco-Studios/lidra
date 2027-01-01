module Shelves "Keep things on labeled shelves."

import Shelf, find, empty_shelf, shelves_made from js "./shelf.js"

fn stocked(label: Text) -> Shelf fails JSError {
  const shelf = try Shelf(label)
  const _ = try shelf.put("tea")
  shelf
}

fn run(terminal: system.Terminal) fails JSError {
  const top = try stocked("top")
  const low = try empty_shelf()
  const size = try low.take_from(other: top)
  terminal.print("{size} on the shelf labeled {try low.label()}")
  terminal.print((try low.all()).join(", "))
  terminal.print("{try shelves_made()} shelves made")
  const found = try find(shelves: [top, low], label: "top")
  terminal.print(if found is Some(_) { "found" } else { "not found" })
  const missing = try find(shelves: [top, low], label: "middle")
  terminal.print(if missing is Some(_) { "found" } else { "not found" })
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    JSError as problem => system.exit(1, saying: problem.message)
  }
}
