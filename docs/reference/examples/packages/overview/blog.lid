goal Blog "Give every post an address."

module Blog for Blog

import slugify from js "slugify" for Blog

fn address(title: Text) -> Text fails JSError {
  try slugify(title, lower: true, strict: true)
}
test address("Hello, World!") == "hello-world"

fn main(terminal: Terminal) fails JSError {
  terminal.print(try address("Packages in Lidra"))
}
