goal Boxes "Pack things into named boxes."

module Boxes for Boxes

import Box, each from python "boxes.py" for Boxes

fn main(terminal: Terminal) fails PythonError {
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
