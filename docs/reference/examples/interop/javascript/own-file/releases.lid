goal Releases "Name each release of a package."
  rule named "A release is named by its version."

module Releases for Releases

import release from js "./steps.js" for Releases
  access none

fn name_of(text: Text) -> Text fails JSError {
  const made = try release(text)
  try made.label()
}

fn main(terminal: Terminal) fails JSError {
  terminal.print(try name_of("1.2.3"))
}

test named: name_of("1.2.3") == "Release 1.2.3"
