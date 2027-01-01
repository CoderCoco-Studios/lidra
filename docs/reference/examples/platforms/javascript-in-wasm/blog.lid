module Blog "Turn a title into the last part of a web address."

import slugify from js "slugify"

fn address(title: Text) -> Text fails JSError { try slugify(title) }
test address("Hello, World") == "Hello-World"

fn main(terminal: Terminal, settings: Settings) fails JSError {
  for title in settings.words { terminal.print(try address(title)) }
}
