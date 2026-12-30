goal Calls "Show how a Lidra call reaches each kind of Python input."

module Calls for Calls

import join,
  tag,
  longest,
  describe,
  kind_of,
  speed,
  check from python "words.py" for Calls
  error ValueError as BadWord

error BadWord "That is no word."

fn main(terminal: Terminal) fails PythonError, BadWord {
  terminal.print(try join(["tea", "milk"]))
  terminal.print(try join(words: ["tea", "milk"], between: " and ", end: "."))
  terminal.print(try tag(text: "tea", by: "b"))
  terminal.print(try longest(["tea", "kettle", "milk"]))
  terminal.print(try describe(sizes: ["cups": 6, "pots": 1]))
  terminal.print(try kind_of("tea".bytes))
  const quick = try speed("fast")
  terminal.print("{quick}")
  match check("") {
    BadWord => terminal.print("a bad word")
    PythonError(said) => terminal.print(said)
    word => terminal.print(word)
  }
}
