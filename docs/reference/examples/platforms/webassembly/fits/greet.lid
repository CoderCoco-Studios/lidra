module Greet "Greet whoever is named."

fn greeting(name: Text) -> Text { "Hello, {name}." }
test greeting("Ada") == "Hello, Ada."

fn main(terminal: system.Terminal, settings: system.Settings) {
  for name in settings.words { terminal.print(greeting(name)) }
}
