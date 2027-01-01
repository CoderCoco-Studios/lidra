module Blog "Give every post an address."

import slugify from js "slugify"

fn address(title: Text) -> Text fails JSError {
  try slugify(title, lower: true, strict: true)
}
test address("Hello, World!") == "hello-world"

fn run(terminal: system.Terminal) fails JSError {
  terminal.print(try address("Packages in Lidra"))
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    JSError as problem => system.exit(1, saying: problem.message)
  }
}
