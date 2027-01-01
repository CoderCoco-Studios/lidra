module Calls "Show how a Lidra call reaches each kind of Python input."

import join,
  tag,
  longest,
  describe,
  kind_of,
  speed,
  check from python "words.py"
  error ValueError as BadWord

error BadWord "That is no word."

fn run(terminal: system.Terminal) fails PythonError, BadWord {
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

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    PythonError | BadWord as problem => system.exit(1, saying: problem.message)
  }
}
