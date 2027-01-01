module Boxes "Pack things into named boxes."

import Box, each from python "boxes.py"

fn run(terminal: system.Terminal) fails PythonError {
  const box = try Box(name: "kitchen", room: 2)
  const _ = try box.put("kettle")
  const _ = try box.put("cups")
  terminal.print(try box.title())
  terminal.print("{try box.room()} places, {try box.count()} used")
  terminal.print(try box.item(1))
  terminal.print(try box.to_text())
  terminal.print("{try Box.total()} made")
  const loud = try each(
    words: ["tea", "milk"],
    change: fn(word) { word.uppercase() },
  )
  terminal.print(loud.join(" "))
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    PythonError as problem => system.exit(1, saying: problem.message)
  }
}
