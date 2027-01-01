module Access "Show how a program is given the kinds of access it uses."

fn greet(terminal: system.Terminal, clock: system.Clock, names: List<Text>) {
  const name = names.first() else "you"
  terminal.print("Hello, {name}. It is {clock.today().to_text()}.")
}
test {
  const terminal = system.Terminal.mock()
  greet(terminal, clock: system.Clock.mock(), names: ["Ann"])
  terminal.printed() == ["Hello, Ann. It is 2000-01-01."]
}

fn main(
  terminal: system.Terminal,
  clock: system.Clock,
  settings: system.Settings,
) { greet(terminal, clock, names: settings.words) }
