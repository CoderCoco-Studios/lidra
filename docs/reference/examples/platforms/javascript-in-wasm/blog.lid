goal Blog "Turn a title into the last part of a web address."

module Blog for Blog

import slugify from js "slugify" for Blog

fn address(title: Text) -> Text fails JSError { try slugify(title) }
test address("Hello, World") == "Hello-World"

fn main(terminal: Terminal, settings: Settings) fails JSError {
  for title in settings.words { terminal.print(try address(title)) }
}
