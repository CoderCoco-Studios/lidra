goal Shelves "Keep things on labeled shelves."

module Shelves for Shelves

import Shelf from js "./shelf.js" for Shelves

fn main(terminal: Terminal) fails JSError {
  const top = try Shelf("top")
  const low = try Shelf("low")
  if top == low { terminal.print("the same shelf") }
  terminal.print(Json.write(top))
}
