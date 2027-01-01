module Greet "Greet whoever is named on the command line."

fn greeting(name: Text) -> Text { "Hello, {name}." }
test greeting("Ann") == "Hello, Ann."

fn main(terminal: system.Terminal, settings: system.Settings) {
  const name = settings.words.first() else "you"
  terminal.print(greeting(name))
}
