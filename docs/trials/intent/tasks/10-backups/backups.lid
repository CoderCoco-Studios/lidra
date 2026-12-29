goal Backups "Look after a folder of backups."
  rule three_stay "The three newest backups are never removed, however old they are. The backup job once stopped for months without anybody noticing."

module Backups for Backups

error StillNeeded(name: Text) "{name} is one of the three newest."
error Unknown "Say: list, or remove <name>."

fn newest_first(names: List<Text>) -> List<Text> { names.sorted().reversed() }

fn remove(files: Files, name: Text) fails StillNeeded, NoSuchFile, FileError
  keeps three_stay
{
  const kept = newest_first(try files.list(".")).take(3)
  if kept.contains(name) { fail StillNeeded(name) }
  try files.remove(name)
}
test three_stay: remove(
  files: Files.mock(["2026-01-01": "a"]),
  name: "2026-01-01",
) fails StillNeeded("2026-01-01")

fn work(files: Files, words: List<Text>) -> List<Text>
  fails StillNeeded, Unknown, NoSuchFile, FileError
{
  match words {
    ["list"] => newest_first(try files.list("."))
    ["remove", name] => {
      try remove(files, name)
      ["removed {name}"]
    }
    _ => fail Unknown
  }
}
test work(files: Files.mock([:]), words: []) fails Unknown

fn main(terminal: Terminal, files: Files, settings: Settings)
  fails StillNeeded, Unknown, NoSuchFile, FileError
{
  const backups = files.inside("backups")
  for line in try work(files: backups, words: settings.words) {
    terminal.print(line)
  }
}
