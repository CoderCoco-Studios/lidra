module OpenFiles "Show files opened bit by bit."

fn longest(files: system.Files, name: Text) -> Text
  fails NoSuchFile, FileError
{
  var found = ""
  try with file = files.open(name) {
    for line in try file.lines() {
      if line.characters.count > found.characters.count { found = line }
    }
  }
  found
}
test longest(
  files: system.Files.mock(["a.txt": "tea\nmilk\nrye"]),
  name: "a.txt",
) == "milk"
test longest(
  files: system.Files.mock(),
  name: "a.txt",
) fails NoSuchFile("a.txt")

fn log(files: system.Files, line: Text) fails FileError {
  try with file = files.add_to("log.txt") { try file.write_line(line) }
}
test {
  const files = system.Files.mock()
  log(files, line: "one")
  log(files, line: "two")
  files.read_text("log.txt") == "one\ntwo\n"
}

fn run(terminal: system.Terminal, files: system.Files)
  fails NoSuchFile, AlreadyThere, FileError, NotText
{
  try with file = files.create("list.txt") {
    try file.write("Tea")
    try file.write_line(", green")
    try file.write_bytes("Milk\n".bytes)
    try file.keep()
  }
  try log(files, line: "started")
  try log(files, line: "stopped")
  terminal.print(try files.read_text("log.txt"))
  terminal.print(try longest(files, name: "list.txt"))
  try with file = files.open("list.txt") {
    terminal.print("{file.size} bytes, at {file.place}")
    const three = try file.read(3)
    terminal.print("{try three.to_text()}, now at {file.place}")
    try file.go_to(5)
    for line in try file.lines() { terminal.print(line) }
    terminal.print("at {file.place}")
    terminal.print("{(try file.read(4)).count} bytes at the end")
  }
  try with old = files.open("list.txt"), copy = files.create("copy.txt") {
    for line in try old.lines() { try copy.write_line(line.uppercase()) }
  }
  terminal.print(try files.read_text("copy.txt"))
  try with file = files.edit("list.txt") {
    try file.go_to(5)
    try file.write("black")
    try file.cut(at: 10)
    try file.write_line("!")
    try file.go_to(0)
    terminal.print(try file.read(file.size).to_text())
    try file.go_to(14)
    try file.write("x")
    try file.keep()
    terminal.print("{file.size} bytes")
  }
  terminal.print((try files.read_bytes("list.txt")).to_hex())
  match with file = files.create_new("list.txt") { try file.write("new") } {
    AlreadyThere as problem => terminal.print(problem.message)
    FileError as problem => terminal.print(problem.message)
  }
  match with file = files.edit("none.txt") { try file.cut(at: 0) } {
    NoSuchFile as problem => terminal.print(problem.message)
    FileError as problem => terminal.print(problem.message)
  }
  try with file = files.create_new("new.txt") { try file.write_line("fresh") }
  for name in ["list.txt", "log.txt", "new.txt", "copy.txt"] {
    try files.remove(name)
  }
}

fn main(terminal: system.Terminal, files: system.Files) exits 1 {
  match run(terminal, files) {
    NoSuchFile | AlreadyThere | FileError | NotText as problem => system.exit(
      1,
      saying: problem.message,
    )
  }
}
