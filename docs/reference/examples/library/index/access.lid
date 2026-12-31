goal Access "Show how a program is given the kinds of access it uses."

module Access for Access

fn greet(terminal: Terminal, clock: Clock, names: List<Text>) {
  const name = names.first() else "you"
  terminal.print("Hello, {name}. It is {clock.today().to_text()}.")
}
test {
  const terminal = Terminal.mock()
  greet(terminal, clock: Clock.mock(), names: ["Ann"])
  terminal.printed() == ["Hello, Ann. It is 2000-01-01."]
}

fn main(terminal: Terminal, clock: Clock, settings: Settings) {
  greet(terminal, clock, names: settings.words)
}
