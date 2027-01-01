module Numbered "Copy a file of any size, with a number before each line."
  rule from_one "The first line is numbered 1."
  choice line_by_line "Reads and writes one line at a time. Whole file at once lost: logs can be larger than memory."

error NoName "Give the name of one file."

fn copy(files: system.Files, name: Text) -> Int fails NoSuchFile, FileError
  keeps from_one, line_by_line
{
  var written = 0
  try with source = files.open(name), target = files.create("{name}.numbered") {
    for position, line in try source.lines() {
      try target.write_line("{position + 1} {line}")
      written += 1
    }
  }
  written
}
test from_one {
  const files = system.Files.mock(["notes.txt": "milk\ntea"])
  const lines = copy(files, name: "notes.txt")
  lines == 2 and files.read_text("notes.txt.numbered") == "1 milk\n2 tea\n"
}

fn run(
  terminal: system.Terminal,
  settings: system.Settings,
  files: system.Files,
)
  fails NoName, NoSuchFile, FileError
{
  const name = match settings.words {
    [only] => only
    _ => fail NoName
  }
  const lines = try copy(files, name)
  terminal.print("{lines} lines written to {name}.numbered")
}

fn main(
  terminal: system.Terminal,
  settings: system.Settings,
  files: system.Files,
)
  exits 1
{
  match run(terminal, settings, files) {
    NoName | NoSuchFile | FileError as problem => system.exit(
      1,
      saying: problem.message,
    )
  }
}
