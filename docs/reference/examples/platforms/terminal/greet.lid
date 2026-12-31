goal Greet "Greet whoever is named."

module Greet for Greet

fn greeting(name: Text) -> Text { "Hello, {name}." }
test greeting("Ada") == "Hello, Ada."

fn main(terminal: Terminal, settings: Settings) {
  for name in settings.words { terminal.print(greeting(name)) }
}
