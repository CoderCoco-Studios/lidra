goal Fees "Work out a late fee."

module Fees for Fees

fn main(terminal: Terminal, files: Files) fails NoSuchFile, FileError {
  terminal.print(try files.read_text("loans.csv"))
}
