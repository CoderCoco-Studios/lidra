module Log "Add a line to a log, and say plainly when that did not work."
  rule says_so "A line that could not be written is reported, not lost in silence."

fn write(files: system.Files, line: Text) fails FileError {
  try with log = files.add_to("app.log") { try log.write_line(line) }
}

fn note(files: system.Files, line: Text) -> Text
  keeps says_so
{
  match write(files, line) {
    FileError(why) => return "Not noted: {why}."
  }
  "Noted."
}
test note(files: system.Files.mock([:]), line: "started") == "Noted."
test says_so: note(
  files: system.Files.mock([:], full: true),
  line: "started",
) == "Not noted: no space left on device."

fn set_score(files: system.Files, player: Int, score: Int)
  fails NoSuchFile, FileError
{
  try with file = files.edit("scores.bin") {
    try file.go_to(player * 4)
    try file.write_bytes(Bytes.from_number(
      number: score,
      size: 4,
      order: Little,
    ))
  }
}
test {
  const files = system.Files.mock(["scores.bin": "aaaabbbb"])
  set_score(files, player: 1, score: 0x41414141)
  files.read_text("scores.bin") == "aaaaAAAA"
}

fn main(terminal: system.Terminal, files: system.Files) {
  terminal.print(note(files, line: "started"))
  terminal.print(note(files, line: "stopped"))
}
