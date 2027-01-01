goal Backups "Look after a folder of backups."
  rule three_stay "The three newest backups are never removed, however old they are. The backup job once stopped for months without anybody noticing."
  rule only_older "Clearing never removes a backup made on the day given, or after it."
  choice clear_keeps_three "Clearing passes over the three newest even when they are older than the day, and removes the rest. Refusing the whole command lost: the disk would stay full."

module Backups for Backups

error StillNeeded(name: Text) "{name} is one of the three newest."
error Unknown "Say: list, remove <name>, or clear <day>."

fn newest_first(names: List<Text>) -> List<Text> { names.sorted().reversed() }

fn remove(files: system.Files, name: Text) fails StillNeeded, NoSuchFile, FileError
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

fn made_before(name: Text, day: Date) -> Bool {
  match Date.read(name) {
    made => made < day
    NotADate => false
  }
}

fn clear(files: system.Files, day: Date) -> List<Text>
  fails StillNeeded, NoSuchFile, FileError
  keeps three_stay, only_older, clear_keeps_three
{
  const backups = newest_first(try files.list(".")).filter(fn(name) {
    match Date.read(name) {
      _ => true
      NotADate => false
    }
  })
  const old = backups.drop(3)
    .reversed()
    .filter(fn(name) { made_before(name, day) })
  for name in old { try remove(files, name) }
  old
}
test three_stay: clear(
  files: system.Files.mock([
    "2026-01-01": "a",
    "2026-01-02": "b",
    "2026-01-03": "c",
  ]),
  day: Date(year: 2027, month: 1, day: 1),
) == []
test clear_keeps_three: clear(
  files: system.Files.mock([
    "2026-01-04": "d",
    "2026-01-02": "b",
    "2026-01-01": "a",
    "2026-01-05": "e",
    "2026-01-03": "c",
  ]),
  day: Date(year: 2027, month: 1, day: 1),
) == ["2026-01-01", "2026-01-02"]
test only_older {
  const files = system.Files.mock([
    "2026-10-30": "a",
    "2026-11-01": "b",
    "2026-11-02": "c",
    "2026-11-03": "d",
    "2026-11-04": "e",
  ])
  const said = work(files, words: ["clear", "2026-11-01"])
  const left = work(files, words: ["list"])
  said == ["removed 2026-10-30"] and left.count == 4
}

fn work(files: system.Files, words: List<Text>) -> List<Text>
  fails StillNeeded, Unknown, NotADate, NoSuchFile, FileError
{
  match words {
    ["list"] => newest_first(try files.list("."))
    ["remove", name] => {
      try remove(files, name)
      ["removed {name}"]
    }
    ["clear", word] => {
      const day = try Date.read(word)
      const removed = try clear(files, day)
      removed.map(fn(name) { "removed {name}" })
    }
    _ => fail Unknown
  }
}
test work(files: system.Files.mock([:]), words: []) fails Unknown
test work(files: system.Files.mock([:]), words: ["clear", "soon"]) fails NotADate

fn run(terminal: system.Terminal, files: system.Files, settings: system.Settings)
  fails StillNeeded, Unknown, NotADate, NoSuchFile, FileError
{
  const backups = files.inside("backups")
  for line in try work(files: backups, words: settings.words) {
    terminal.print(line)
  }
}

fn main(terminal: system.Terminal, files: system.Files, settings: system.Settings) exits 1 {
  match run(terminal, files, settings) {
    StillNeeded | Unknown | NotADate | NoSuchFile | FileError as problem => system.exit(1, saying: problem.message)
  }
}
