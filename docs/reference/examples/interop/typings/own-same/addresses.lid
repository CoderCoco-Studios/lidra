module Addresses "Give every post a web address made from its title."
  rule plain "An address has only small letters, digits and hyphens."

import slugify from js "slugify"

fn address(title: Text) -> Text fails JSError {
  try slugify(title, lower: true, strict: true)
}

fn main(terminal: Terminal) fails JSError {
  terminal.print(try address("Hello, World!"))
}

test plain: address("Hello, World!") == "hello-world"
