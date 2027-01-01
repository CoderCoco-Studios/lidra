goal Backups "Look after a folder of backups."
  rule three_newest "The three newest backups are never removed."
  rule only_older "Clearing removes only backups made before the day given."
  choice clear_skips_newest "Clearing past one of the three newest keeps it, says so, and removes the rest. Refusing the whole command lost: the disk still needs room."

module Backups for Backups

error StillNeeded(name: Text) "{name} is one of the three newest."
error Unknown "Say: list, remove <name>, or clear <day>."

fn newest_first(names: List<Text>) -> List<Text> { names.sorted().reversed() }

fn remove(files: system.Files, name: Text) fails StillNeeded, NoSuchFile, FileError
  keeps three_newest
{
  const kept = newest_first(try files.list(".")).take(3)
  if kept.contains(name) { fail StillNeeded(name) }
  try files.remove(name)
}
test remove(
  files: system.Files.mock(["2026-01-01": "a"]),
  name: "2026-01-01",
) fails StillNeeded("2026-01-01")

test three_newest: remove(
  files: system.Files.mock([
    "2026-01-01": "a",
    "2026-01-02": "b",
    "2026-01-03": "c",
  ]),
  name: "2026-01-01",
) fails StillNeeded("2026-01-01")

fn is_backup(name: Text) -> Bool {
  match Date.read(name) {
    _ => true
    NotADate => false
  }
}

fn made_before(name: Text, day: Date) -> Bool {
  match Date.read(name) {
    made => made < day
    NotADate => false
  }
}

fn clear(files: system.Files, day: Date) -> List<Text>
  fails StillNeeded, NoSuchFile, FileError
  keeps three_newest, only_older, clear_skips_newest
{
  const backups = (try files.list(".")).filter(is_backup)
  const kept = newest_first(backups).take(3)
  var said: List<Text> = []
  for name in backups.sorted() {
    if made_before(name, day) {
      if kept.contains(name) {
        said = said.add("kept {name}: one of the three newest")
      } else {
        try remove(files, name)
        said = said.add("removed {name}")
      }
    }
  }
  said
}
test clear_skips_newest {
  const files = system.Files.mock([
    "2026-01-01": "a",
    "2026-01-02": "b",
    "2026-01-03": "c",
    "2026-01-04": "d",
    "notes": "not a backup",
  ])
  const said = clear(files, day: Date(year: 2027, month: 1, day: 1))
  said == [
    "removed 2026-01-01",
    "kept 2026-01-02: one of the three newest",
    "kept 2026-01-03: one of the three newest",
    "kept 2026-01-04: one of the three newest",
  ]
}
test only_older {
  const files = system.Files.mock([
    "2026-10-31": "b",
    "2026-10-30": "a",
    "2026-11-01": "c",
    "2026-11-02": "d",
    "2026-11-03": "e",
    "2026-11-04": "f",
  ])
  const said = clear(files, day: Date(year: 2026, month: 11, day: 1))
  (
    said == ["removed 2026-10-30", "removed 2026-10-31"] and
    files.list(".").count == 4
  )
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
    ["clear", day] => {
      const before = try Date.read(day)
      try clear(files, day: before)
    }
    _ => fail Unknown
  }
}
test work(files: system.Files.mock([:]), words: []) fails Unknown
test work(files: system.Files.mock([:]), words: ["clear", "lately"]) fails NotADate
test {
  const files = system.Files.mock([
    "2026-10-30": "a",
    "2026-11-01": "b",
    "2026-11-02": "c",
    "2026-11-03": "d",
  ])
  work(files, words: ["clear", "2026-11-01"]) == ["removed 2026-10-30"]
}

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
