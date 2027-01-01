module Fees "Work out a late fee."

fn run(terminal: system.Terminal, files: system.Files)
  fails NoSuchFile, FileError
{
  terminal.print(try files.read_text("loans.csv"))
}

fn main(terminal: system.Terminal, files: system.Files) exits 1 {
  match run(terminal, files) {
    NoSuchFile | FileError as problem => system.exit(1, saying: problem.message)
  }
}
