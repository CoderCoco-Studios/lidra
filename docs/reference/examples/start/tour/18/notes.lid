goal Notes "Count the lines of a note."

module Notes for Notes

fn lines_in(files: Files, name: Text) -> Int fails NoSuchFile, FileError {
  const text = try files.read_text(name)
  text.lines().count
}
test {
  const files = Files.mock(["note.txt": "milk\neggs\ntea"])
  lines_in(files, name: "note.txt") == 3
}
test lines_in(
  files: Files.mock([:]),
  name: "none.txt",
) fails NoSuchFile("none.txt")

fn main(terminal: Terminal, files: Files) fails NoSuchFile, FileError {
  const count = try lines_in(files, name: "note.txt")
  terminal.print("{count} lines")
}
