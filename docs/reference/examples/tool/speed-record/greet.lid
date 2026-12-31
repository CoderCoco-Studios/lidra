goal Greet "Greet whoever is named on the command line."

module Greet for Greet

error NoName "Give a name or more."

fn greeting(name: Text) -> Text { "Hello, {name}!" }
test greeting("Ann") == "Hello, Ann!"

fn main(terminal: Terminal, settings: Settings) fails NoName {
  if settings.words.is_empty() { fail NoName }
  for name in settings.words { terminal.print(greeting(name)) }
}
