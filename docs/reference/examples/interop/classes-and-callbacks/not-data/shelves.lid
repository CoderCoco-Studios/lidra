module Shelves "Keep things on labeled shelves."

import Shelf from js "./shelf.js"

fn main(terminal: Terminal) fails JSError {
  const top = try Shelf("top")
  const low = try Shelf("low")
  if top == low { terminal.print("the same shelf") }
  terminal.print(Json.write(top))
}
