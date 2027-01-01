module Notes "Count the lines of a note."

fn lines_in(files: system.Files, name: Text) -> Int
  fails NoSuchFile, FileError
{
  const text = try files.read_text(name)
  text.lines().count
}
test {
  const files = system.Files.mock(["note.txt": "milk\neggs\ntea"])
  lines_in(files, name: "note.txt") == 3
}
test lines_in(
  files: system.Files.mock([:]),
  name: "none.txt",
) fails NoSuchFile("none.txt")

fn run(terminal: system.Terminal, files: system.Files)
  fails NoSuchFile, FileError
{
  const count = try lines_in(files, name: "note.txt")
  terminal.print("{count} lines")
}

fn main(terminal: system.Terminal, files: system.Files) exits 1 {
  match run(terminal, files) {
    NoSuchFile | FileError as problem => system.exit(1, saying: problem.message)
  }
}
