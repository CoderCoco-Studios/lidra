module Notes "Keep short notes in one folder, and never touch anything else."
  rule stays_inside "A note is never read or written outside the notes folder."

error NoNote(name: Text) "There is no note called {name}."

fn save(files: system.Files, name: Text, text: Text) fails FileError {
  try files.write_text(name: "{name}.txt", text)
}

fn load(files: system.Files, name: Text) -> Text fails NoNote, FileError {
  match files.read_text("{name}.txt") {
    text => text
    NoSuchFile => fail NoNote(name)
    FileError as problem => fail problem
  }
}
test {
  const files = system.Files.mock(["milk.txt": "Buy milk"])
  load(files, name: "milk") == "Buy milk"
}
test load(files: system.Files.mock([:]), name: "eggs") fails NoNote("eggs")

fn run(
  terminal: system.Terminal,
  files: system.Files,
  settings: system.Settings,
)
  fails NoNote, FileError
{
  const notes = files.inside("notes")
  match settings.words {
    [name] => terminal.print(try load(files: notes, name))
    [name, ..words] => try save(files: notes, name, text: words.join(" "))
    _ => terminal.print("Give a name, and words to save under it.")
  }
}

fn main(
  terminal: system.Terminal,
  files: system.Files,
  settings: system.Settings,
)
  exits 1
{
  match run(terminal, files, settings) {
    NoNote | FileError as problem => system.exit(1, saying: problem.message)
  }
}

test stays_inside {
  const files = system.Files.mock([
    "secret.txt": "1234",
    "notes/milk.txt": "Buy milk",
  ])
  const notes = files.inside("notes")
  match notes.read_text("../secret.txt") {
    _ => false
    NoSuchFile => false
    FileError(why) => why == "it is outside the folder notes"
  }
}
