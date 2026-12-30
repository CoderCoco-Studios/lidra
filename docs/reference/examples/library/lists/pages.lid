goal Pages "Count the words of several files at once."

module Pages for Pages

fn words(files: Files, name: Text) -> Int fails NoSuchFile, FileError {
  const text = try files.read_text(name)
  text.words().count
}

fn counts(files: Files, names: List<Text>) -> List<Int>
  fails NoSuchFile, FileError
{
  try names.map_together(
    fn(name) { try words(files, name) },
    limit: 4,
  )
}
test {
  const files = Files.mock(["a.txt": "one two", "b.txt": "three"])
  counts(files, names: ["a.txt", "b.txt"]) == [2, 1]
}
test counts(
  files: Files.mock(["b.txt": "x"]),
  names: ["a.txt", "b.txt", "c.txt"],
) fails NoSuchFile("a.txt")

fn main(terminal: Terminal, files: Files, settings: Settings) {
  const line = match counts(files, names: settings.words) {
    all => "{all.sum()} words in {all.count} files"
    NoSuchFile as problem => problem.message
    FileError as problem => problem.message
  }
  terminal.print(line)
}
