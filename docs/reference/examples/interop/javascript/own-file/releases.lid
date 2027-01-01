module Releases "Name each release of a package."
  rule named "A release is named by its version."

import release from js "./steps.js"
  access none

fn name_of(text: Text) -> Text fails JSError {
  const made = try release(text)
  try made.label()
}

fn run(terminal: system.Terminal) fails JSError {
  terminal.print(try name_of("1.2.3"))
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    JSError as problem => system.exit(1, saying: problem.message)
  }
}

test named: name_of("1.2.3") == "Release 1.2.3"
