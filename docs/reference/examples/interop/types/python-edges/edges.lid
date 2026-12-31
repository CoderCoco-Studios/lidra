goal Edges "Show values that do not cross as they are."

module Edges for Edges

import big, now_here, describe from python "values.py" for Edges

fn main(terminal: Terminal) {
  const ratio: Float = 2.5
  match describe(ratio) {
    PythonError(said) => terminal.print(said)
    kind => terminal.print(kind)
  }
  match big() {
    PythonError(said) => terminal.print(said)
    number => terminal.print("{number}")
  }
  match now_here() {
    PythonError(said) => terminal.print(said)
    time => terminal.print(time.to_text())
  }
}
