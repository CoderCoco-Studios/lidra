goal Notes "Show a long note on one short line."
  rule short "A shortened note is never longer than its limit."

module Notes for Notes

import shorten from python "textwrap" for Notes
  access none

fn preview(note: Text) -> Text fails PythonError {
  try shorten(text: note, width: 24, placeholder: " ...")
}

fn main(terminal: Terminal) fails PythonError {
  terminal.print(try preview("Buy tea, milk and a new kettle before Friday"))
}

test short: preview(
  "Buy tea, milk and a new kettle before Friday",
).characters.count <= 24
