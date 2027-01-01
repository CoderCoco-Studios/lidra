module Longest "Find the longest line of a file of any size."
  rule one_at_a_time "Only one line is held in memory at a time."

error NoName "Give the name of one file."

fn longest(files: system.Files, name: Text) -> Text fails NoSuchFile, FileError
  keeps one_at_a_time
{
  try with file = files.open(name) {
    var best = ""
    for line in try file.lines() {
      if line.characters.count > best.characters.count { best = line }
    }
    best
  }
}
test one_at_a_time {
  const files = system.Files.mock(["notes.txt": "milk\ngreen tea\neggs"])
  longest(files, name: "notes.txt") == "green tea"
}
test longest(
  files: system.Files.mock([:]),
  name: "none.txt",
) fails NoSuchFile("none.txt")

fn first_with(files: system.Files, name: Text, word: Text) -> Option<Text>
  fails NoSuchFile, FileError
{
  try with file = files.open(name) {
    for line in try file.lines() {
      if line.contains(word) { return Some(line) }
    }
  }
  None
}
test first_with(
  files: system.Files.mock(["a.txt": "milk\ngreen tea"]),
  name: "a.txt",
  word: "tea",
) == Some("green tea")

fn opened(files: system.Files, name: Text) -> Reader
  fails NoSuchFile, FileError
{
  try files.open("{name}.txt")
}

fn size(files: system.Files, name: Text) -> Int fails NoSuchFile, FileError {
  try with file = opened(files, name) { file.size }
}
test size(files: system.Files.mock(["a.txt": "milk"]), name: "a") == 4

fn count_lines(file: Reader) -> Int fails FileError {
  var count = 0
  for _ in try file.lines() { count += 1 }
  count
}

fn lines_in(files: system.Files, name: Text) -> Int
  fails NoSuchFile, FileError
{
  try with file = files.open(name) { try count_lines(file) }
}
test lines_in(
  files: system.Files.mock(["a.txt": "milk\ntea"]),
  name: "a.txt",
) == 2

fn run(
  terminal: system.Terminal,
  settings: system.Settings,
  files: system.Files,
)
  fails NoName, NoSuchFile, FileError
{
  const name = settings.words.first() else fail NoName
  terminal.print(try longest(files, name))
}

fn main(
  terminal: system.Terminal,
  settings: system.Settings,
  files: system.Files,
)
  exits 1
{
  match run(terminal, settings, files) {
    NoName | NoSuchFile | FileError as problem => system.exit(
      1,
      saying: problem.message,
    )
  }
}
