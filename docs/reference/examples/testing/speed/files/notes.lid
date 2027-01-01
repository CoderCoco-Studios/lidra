module Notes "Count the lines of a notes file."

fn count(files: system.Files) -> Int fails NoSuchFile, FileError {
  (try files.read_text("notes.txt")).lines().count
}

speed "counting three lines" {
  count(system.Files.mock(["notes.txt": "a\nb\nc"]))
}

fn run(terminal: system.Terminal, files: system.Files)
  fails NoSuchFile, FileError
{
  const lines = try count(files)
  terminal.print("{lines}")
}

fn main(terminal: system.Terminal, files: system.Files) exits 1 {
  match run(terminal, files) {
    NoSuchFile | FileError as problem => system.exit(1, saying: problem.message)
  }
}
