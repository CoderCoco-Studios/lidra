goal Counts "Add up what a tea shop sold."

module Counts for Counts

fn main(terminal: Terminal, files: Files) fails NoSuchFile, FileError {
  try with source = files.open("sold.txt") {
    for line in source.lines() { terminal.print(line) }
  }
}
