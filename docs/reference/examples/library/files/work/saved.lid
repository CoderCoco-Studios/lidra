goal Saved "Show the folder that the system keeps for an app."

module Saved for Saved

fn remember(files: Files, note: Text) fails FileError {
  try files.of_app("notes-example").write_text(name: "last.txt", text: note)
}
test {
  const files = Files.mock()
  remember(files, note: "Milk")
  files.read_text("apps/notes-example/last.txt") == "Milk"
  files.of_app("notes-example").list(".") == ["last.txt"]
}

fn tried(files: Files, called: Text) -> Text {
  match files.of_app(called).write_text(name: "last.txt", text: "x") {
    FileError as problem => return problem.message
  }
  "saved"
}
test tried(
  files: Files.mock(),
  called: "a/b",
) == "last.txt could not be used: that is not a name an app can have."
test tried(
  files: Files.mock().inside("data"),
  called: "notes",
) == "last.txt could not be used: what apps save is outside its folder."

fn as_text(files: Files) -> Text {
  match files.read_text("mark.bin") {
    text => text
    NoSuchFile as problem => problem.message
    FileError as problem => problem.message
  }
}
test {
  const files = Files.mock()
  files.write_bytes(name: "mark.bin", bytes: Bytes.from_list([255, 254]))
  as_text(files) == "mark.bin could not be used: it is not UTF-8 text."
}

fn main(terminal: Terminal, files: Files) { terminal.print(as_text(files)) }
