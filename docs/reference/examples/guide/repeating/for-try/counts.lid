module Counts "Add up what a tea shop sold."

fn run(terminal: system.Terminal, files: system.Files)
  fails NoSuchFile, FileError
{
  try files.write_text(name: "sold.txt", text: "tea\ncake\n")
  try with source = files.open("sold.txt") {
    for position, line in try source.lines() {
      terminal.print("{position + 1}: {line}")
    }
  }
}

fn main(terminal: system.Terminal, files: system.Files) exits 1 {
  match run(terminal, files) {
    NoSuchFile | FileError as problem => system.exit(1, saying: problem.message)
  }
}
