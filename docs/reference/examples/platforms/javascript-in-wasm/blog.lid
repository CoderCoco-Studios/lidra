module Blog "Turn a title into the last part of a web address."

import slugify from js "slugify"

fn address(title: Text) -> Text fails JSError { try slugify(title) }
test address("Hello, World") == "Hello-World"

fn run(terminal: system.Terminal, settings: system.Settings) fails JSError {
  for title in settings.words { terminal.print(try address(title)) }
}

fn main(terminal: system.Terminal, settings: system.Settings) exits 1 {
  match run(terminal, settings) {
    JSError as problem => system.exit(1, saying: problem.message)
  }
}
