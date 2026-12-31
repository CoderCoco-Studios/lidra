goal Probe "Read a secret."

module Probe for Probe

fn main(terminal: Terminal) fails NoSuchFile, FileError {
  const files = Files.mock(["secret.txt": "1234"])
  terminal.print(try files.read_text("secret.txt"))
}
