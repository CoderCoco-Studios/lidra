goal Greet "Greet whoever is named on the command line."

module Greet for Greet

fn greeting(name: Text) -> Text { "Hello, {name}." }
test greeting("Ann") == "Hello, Ann."

fn main(terminal: Terminal, settings: Settings) {
  const name = settings.words.first() else "you"
  terminal.print(greeting(name))
}
