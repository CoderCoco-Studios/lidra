module Saved "Show the folder that the system keeps for an app."

fn remember(files: system.Files, note: Text) fails FileError {
  try files.of_app("notes-example").write_text(name: "last.txt", text: note)
}
test {
  const files = system.Files.mock()
  remember(files, note: "Milk")
  files.read_text("apps/notes-example/last.txt") == "Milk"
  files.of_app("notes-example").list(".") == ["last.txt"]
}

fn tried(files: system.Files, called: Text) -> Text {
  match files.of_app(called).write_text(name: "last.txt", text: "x") {
    FileError as problem => return problem.message
  }
  "saved"
}
test tried(
  files: system.Files.mock(),
  called: "a/b",
) == "last.txt could not be used: that is not a name an app can have."
test tried(
  files: system.Files.mock().inside("data"),
  called: "notes",
) == "last.txt could not be used: what apps save is outside its folder."

fn as_text(files: system.Files) -> Text {
  match files.read_text("mark.bin") {
    text => text
    NoSuchFile as problem => problem.message
    FileError as problem => problem.message
  }
}
test {
  const files = system.Files.mock()
  files.write_bytes(name: "mark.bin", bytes: Bytes.from_list([255, 254]))
  as_text(files) == "mark.bin could not be used: it is not UTF-8 text."
}

fn main(terminal: system.Terminal, files: system.Files) {
  terminal.print(as_text(files))
}
