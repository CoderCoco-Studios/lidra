goal Sizes "Say how big a file is in words a person reads."
  rule rounded "A million bytes is 1.0 MB."

module Sizes for Sizes

import naturalsize, intcomma from python "humanize" for Sizes
  access none

fn size(bytes: Int) -> Text fails PythonError { try naturalsize(bytes) }

fn main(terminal: Terminal) fails PythonError {
  terminal.print(try size(1000000))
  terminal.print(try naturalsize(1000000, binary: true))
  terminal.print(try intcomma(1234567))
}

test rounded: size(1000000) == "1.0 MB"
