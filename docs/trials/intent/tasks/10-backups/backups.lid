module Backups "Look after a folder of backups."
  rule three_stay "The three newest backups are never removed, however old they are. The backup job once stopped for months without anybody noticing."

error StillNeeded(name: Text) "{name} is one of the three newest."
error Unknown "Say: list, or remove <name>."

fn newest_first(names: List<Text>) -> List<Text> { names.sorted().reversed() }

fn remove(files: system.Files, name: Text)
  fails StillNeeded, NoSuchFile, FileError
  keeps three_stay
{
  const kept = newest_first(try files.list(".")).take(3)
  if kept.contains(name) { fail StillNeeded(name) }
  try files.remove(name)
}
test three_stay: remove(
  files: system.Files.mock(["2026-01-01": "a"]),
  name: "2026-01-01",
) fails StillNeeded("2026-01-01")

fn work(files: system.Files, words: List<Text>) -> List<Text>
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
test work(files: system.Files.mock([:]), words: []) fails Unknown

fn run(
  terminal: system.Terminal,
  files: system.Files,
  settings: system.Settings,
)
  fails StillNeeded, Unknown, NoSuchFile, FileError
{
  const backups = files.inside("backups")
  for line in try work(files: backups, words: settings.words) {
    terminal.print(line)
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
    StillNeeded | Unknown | NoSuchFile | FileError as problem => system.exit(
      1,
      saying: problem.message,
    )
  }
}
