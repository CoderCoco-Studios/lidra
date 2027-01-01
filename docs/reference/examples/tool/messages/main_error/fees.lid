module Fees "Work out a late fee."

fn main(terminal: Terminal, files: Files) fails NoSuchFile, FileError {
  terminal.print(try files.read_text("loans.csv"))
}
