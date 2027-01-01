module Hello "Greet someone. The smallest useful program."
  rule somebody "With no name given, it greets the world."

fn greeting(name: Text) -> Text { "Hello, {name}!" }
test greeting("world") == "Hello, world!"

fn greetings(names: List<Text>) -> List<Text>
  keeps somebody
{
  if names.is_empty() { return [greeting("world")] }
  names.map(greeting)
}
test greetings(["Ann", "Bo"]) == ["Hello, Ann!", "Hello, Bo!"]

fn main(terminal: system.Terminal, settings: system.Settings) {
  for line in greetings(settings.words) { terminal.print(line) }
}
test somebody: greetings([]) == ["Hello, world!"]
