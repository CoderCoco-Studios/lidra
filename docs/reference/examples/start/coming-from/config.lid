module Config "Read the port a server listens on from its settings file."
  rule has_default "Without a settings file the port is 8080."

error BadPort(line: Text) "\"{line}\" is not a port."

fn port(files: system.Files) -> Int fails BadPort, FileError
  keeps has_default
{
  match files.read_text("server.conf") {
    text => try parsed(text.trimmed())
    NoSuchFile => 8080
    FileError as problem => fail problem
  }
}
test has_default: port(system.Files.mock([:])) == 8080
test port(system.Files.mock(["server.conf": "9000\n"])) == 9000
test port(system.Files.mock(["server.conf": "http"])) fails BadPort("http")

fn parsed(line: Text) -> Int fails BadPort {
  match Int(line) {
    number => number
    NotANumber => fail BadPort(line)
  }
}

fn run(terminal: system.Terminal, files: system.Files)
  fails BadPort, FileError
{
  const found = try port(files)
  terminal.print("Listening on {found}")
}

fn main(terminal: system.Terminal, files: system.Files) exits 1 {
  match run(terminal, files) {
    BadPort | FileError as problem => system.exit(1, saying: problem.message)
  }
}
