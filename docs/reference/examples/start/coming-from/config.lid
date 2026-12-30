goal Config "Read the port a server listens on from its settings file."
  rule has_default "Without a settings file the port is 8080."

module Config for Config

error BadPort(line: Text) "\"{line}\" is not a port."

fn port(files: Files) -> Int fails BadPort, FileError
  keeps has_default
{
  match files.read_text("server.conf") {
    text => try parsed(text.trimmed())
    NoSuchFile => 8080
    FileError as problem => fail problem
  }
}
test has_default: port(Files.mock([:])) == 8080
test port(Files.mock(["server.conf": "9000\n"])) == 9000
test port(Files.mock(["server.conf": "http"])) fails BadPort("http")

fn parsed(line: Text) -> Int fails BadPort {
  match Int(line) {
    number => number
    NotANumber => fail BadPort(line)
  }
}

fn main(terminal: Terminal, files: Files) fails BadPort, FileError {
  const found = try port(files)
  terminal.print("Listening on {found}")
}
