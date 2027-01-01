module Loose "End a sentence the way the reader expects."

import finish, parts, say from python "loose.py"

fn run(terminal: system.Terminal) fails PythonError, WrongKind {
  const done = try finish("Buy tea", end: "!")
  const sentence: Text = try Any.read(done)
  terminal.print(sentence)
  const all = try parts(3)
  terminal.print("{all.count} parts")
  terminal.print(try say("hi"))
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    PythonError | WrongKind as problem => system.exit(
      1,
      saying: problem.message,
    )
  }
}
