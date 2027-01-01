module Edges "Show values that do not cross as they are."

import big, now_here, describe from python "values.py"

fn main(terminal: system.Terminal) {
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
