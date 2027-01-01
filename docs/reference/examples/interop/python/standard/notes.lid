module Notes "Show a long note on one short line."
  rule short "A shortened note is never longer than its limit."

import shorten from python "textwrap"
  access none

fn preview(note: Text) -> Text fails PythonError {
  try shorten(text: note, width: 24, placeholder: " ...")
}

fn run(terminal: system.Terminal) fails PythonError {
  terminal.print(try preview("Buy tea, milk and a new kettle before Friday"))
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    PythonError as problem => system.exit(1, saying: problem.message)
  }
}

test short: preview(
  "Buy tea, milk and a new kettle before Friday",
).characters.count <= 24
