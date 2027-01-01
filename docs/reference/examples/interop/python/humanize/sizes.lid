module Sizes "Say how big a file is in words a person reads."
  rule rounded "A million bytes is 1.0 MB."

import naturalsize, intcomma from python "humanize"
  access none

fn size(bytes: Int) -> Text fails PythonError { try naturalsize(bytes) }

fn run(terminal: system.Terminal) fails PythonError {
  terminal.print(try size(1000000))
  terminal.print(try naturalsize(1000000, binary: true))
  terminal.print(try intcomma(1234567))
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    PythonError as problem => system.exit(1, saying: problem.message)
  }
}

test rounded: size(1000000) == "1.0 MB"
