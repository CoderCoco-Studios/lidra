module Probe "Read a secret."

fn run(terminal: system.Terminal) fails NoSuchFile, FileError {
  const files = system.Files.mock(["secret.txt": "1234"])
  terminal.print(try files.read_text("secret.txt"))
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    NoSuchFile | FileError as problem => system.exit(1, saying: problem.message)
  }
}
