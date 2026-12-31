goal Notes "Count the lines of a notes file."

module Notes for Notes

fn count(files: Files) -> Int fails NoSuchFile, FileError {
  (try files.read_text("notes.txt")).lines().count
}

speed "counting three lines" { count(Files.mock(["notes.txt": "a\nb\nc"])) }

fn main(terminal: Terminal, files: Files) fails NoSuchFile, FileError {
  const lines = try count(files)
  terminal.print("{lines}")
}
