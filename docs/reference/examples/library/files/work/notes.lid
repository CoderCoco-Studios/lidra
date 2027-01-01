module Notes "Show what a Files access does."

fn shout(files: system.Files, name: Text) -> Text fails NoSuchFile, FileError {
  const text = try files.read_text(name)
  try files.write_text(name: "loud/{name}", text: text.uppercase())
  text.uppercase()
}
test {
  const files = system.Files.mock(["a.txt": "hello"])
  shout(files, name: "a.txt") == "HELLO"
  files.read_text("loud/a.txt") == "HELLO"
  files.list("loud") == ["a.txt"]
}
test shout(files: system.Files.mock(), name: "a.txt") fails NoSuchFile("a.txt")
test {
  const files = system.Files.mock(["a.txt": "hello"], full: true)
  match shout(files, name: "a.txt") {
    _ => false
    NoSuchFile => false
    FileError as problem => problem.message == "loud/a.txt could not be used: no space left on device."
  }
}

fn run(terminal: system.Terminal, files: system.Files)
  fails NoSuchFile, FileError
{
  try files.write_text(name: "notes/today.txt", text: "Milk\nTea\n")
  terminal.print(try files.read_text("notes/today.txt"))
  const bytes = try files.read_bytes("notes/today.txt")
  terminal.print("{bytes.count} bytes")
  try files.write_bytes(
    name: "notes/mark.bin",
    bytes: Bytes.from_list([80, 75, 3, 4]),
  )
  terminal.print((try files.list("notes")).join(", "))
  const about = try files.about("notes/today.txt")
  terminal.print("{about.size}")
  if not about.is_folder { terminal.print("a file") }
  if (try files.about("notes")).is_folder { terminal.print("a folder") }
  if try files.exists("notes/today.txt") { terminal.print("it exists") }
  if not (try files.exists("notes/tomorrow.txt")) {
    terminal.print("tomorrow does not")
  }
  try files.make_folder("old/2026")
  try files.copy(from: "notes/today.txt", to: "old/2026/today.txt")
  try files.move(from: "notes/mark.bin", to: "old/mark.bin")
  terminal.print((try files.list("old")).join(", "))
  terminal.print((try files.list("notes")).join(", "))
  const notes = files.inside("notes")
  terminal.print(try notes.read_text("today.txt"))
  match notes.read_text("../old/mark.bin") {
    text => terminal.print(text)
    NoSuchFile as problem => terminal.print(problem.message)
    FileError as problem => terminal.print(problem.message)
  }
  match files.read_text("nowhere.txt") {
    text => terminal.print(text)
    NoSuchFile as problem => terminal.print(problem.message)
    FileError as problem => terminal.print(problem.message)
  }
  match files.read_text("old/mark.bin") {
    text => terminal.print(text)
    NoSuchFile as problem => terminal.print(problem.message)
    FileError as problem => terminal.print(problem.message)
  }
  match files.remove("old") {
    NoSuchFile as problem => terminal.print(problem.message)
    FileError as problem => terminal.print(problem.message)
  }
  match files.remove_all("old") {
    NoSuchFile as problem => terminal.print(problem.message)
    FileError as problem => terminal.print(problem.message)
  }
  try files.remove("old/mark.bin")
  try files.inside("old").remove_all("2026")
  try files.remove("old")
  try files.inside(".").remove_all("notes")
  terminal.print((try files.list(".")).join(", "))
}

fn main(terminal: system.Terminal, files: system.Files) exits 1 {
  match run(terminal, files) {
    NoSuchFile | FileError as problem => system.exit(1, saying: problem.message)
  }
}
