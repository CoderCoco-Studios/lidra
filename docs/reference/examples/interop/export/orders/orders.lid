goal Orders "Keep the orders of a shop."

module Orders for Orders

export error Missing(name: Text) "There is no order {name}."

export fn save(name: Text, lines: List<Text>, files: Files) fails FileError {
  try files.write_text(name, text: lines.join("\n"))
}

export fn load(
  name: Text,
  files: Files,
) -> List<Text> fails Missing, FileError {
  match files.read_text(name) {
    text => text.lines()
    NoSuchFile => fail Missing(name)
    FileError(name: path, why) => fail FileError(name: path, why)
  }
}

export fn count(lines: List<Text>) -> Int { lines.count }
