module Echo "Say back what was typed, and the words it was started with."

fn main(terminal: Terminal, settings: Settings) {
  for line in terminal.lines() { terminal.print("heard {line}") }
  for word in settings.words { terminal.print("word {word}") }
  terminal.complain("done")
}
