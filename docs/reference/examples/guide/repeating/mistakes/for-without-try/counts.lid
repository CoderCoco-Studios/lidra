module Counts "Add up what a tea shop sold."

fn run(terminal: system.Terminal, files: system.Files)
  fails NoSuchFile, FileError
{
  try with source = files.open("sold.txt") {
    for line in source.lines() { terminal.print(line) }
  }
}

fn main(terminal: system.Terminal, files: system.Files) exits 1 {
  match run(terminal, files) {
    NoSuchFile | FileError as problem => system.exit(1, saying: problem.message)
  }
}
