module Echo "Say back what was typed, and the words it was started with."

fn main(terminal: system.Terminal, settings: system.Settings) {
  for line in terminal.lines() { terminal.print("heard {line}") }
  for word in settings.words { terminal.print("word {word}") }
  terminal.complain("done")
}
