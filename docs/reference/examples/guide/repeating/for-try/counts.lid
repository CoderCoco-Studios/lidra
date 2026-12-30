goal Counts "Add up what a tea shop sold."

module Counts for Counts

fn main(terminal: Terminal, files: Files) fails NoSuchFile, FileError {
  try files.write_text(name: "sold.txt", text: "tea\ncake\n")
  try with source = files.open("sold.txt") {
    for position, line in try source.lines() {
      terminal.print("{position + 1}: {line}")
    }
  }
}
