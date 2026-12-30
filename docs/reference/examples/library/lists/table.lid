goal Table "Show the bug of writing to a list position that does not exist."

module Table for Table

fn main(terminal: Terminal, settings: Settings) {
  var scores = [0, 0, 0]
  const place = settings.words.count + 3
  scores[place] = 10
  terminal.print("{scores.sum()}")
}
