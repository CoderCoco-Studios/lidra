module Addresses "Give every post a web address made from its title."
  rule plain "An address has only small letters, digits and hyphens."

import slugify from js "slugify"

fn address(title: Text) -> Text fails JSError {
  try slugify(title, lower: true, strict: true)
}

fn run(terminal: system.Terminal) fails JSError {
  terminal.print(try address("Hello, World!"))
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    JSError as problem => system.exit(1, saying: problem.message)
  }
}

test plain: address("Hello, World!") == "hello-world"
