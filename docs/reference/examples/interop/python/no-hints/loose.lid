goal Loose "End a sentence the way the reader expects."

module Loose for Loose

import finish, parts, say from python "loose.py" for Loose

fn main(terminal: Terminal) fails PythonError, WrongKind {
  const done = try finish("Buy tea", end: "!")
  const sentence: Text = try Any.read(done)
  terminal.print(sentence)
  const all = try parts(3)
  terminal.print("{all.count} parts")
  terminal.print(try say("hi"))
}
