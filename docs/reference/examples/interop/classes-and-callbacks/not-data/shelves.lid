module Shelves "Keep things on labeled shelves."

import Shelf from js "./shelf.js"

fn run(terminal: system.Terminal) fails JSError {
  const top = try Shelf("top")
  const low = try Shelf("low")
  if top == low { terminal.print("the same shelf") }
  terminal.print(Json.write(top))
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    JSError as problem => system.exit(1, saying: problem.message)
  }
}
