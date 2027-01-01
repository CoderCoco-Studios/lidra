module Greet "Greet whoever is named on the command line."

error NoName "Give a name or more."

fn greeting(name: Text) -> Text { "Hello, {name}!" }
test greeting("Ann") == "Hello, Ann!"

fn run(terminal: system.Terminal, settings: system.Settings) fails NoName {
  if settings.words.is_empty() { fail NoName }
  for name in settings.words { terminal.print(greeting(name)) }
}

fn main(terminal: system.Terminal, settings: system.Settings) exits 1 {
  match run(terminal, settings) {
    NoName as problem => system.exit(1, saying: problem.message)
  }
}
