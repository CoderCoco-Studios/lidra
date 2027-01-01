module Journal "Keep a dated line a day in a file, and never lose one."
  rule dated "Every line starts with the day it was written."
  rule kept "Earlier lines stay when a new one is added."
  rule says_full "When the disk is full, the person is told and nothing is half written."

error NotSaved(why: Text) "The line was not saved: {why}"

fn add(files: system.Files, clock: system.Clock, line: Text) fails NotSaved
  keeps dated, kept, says_full
{
  const before = match files.read_text("journal.txt") {
    text => text
    NoSuchFile => ""
    FileError as problem => fail NotSaved(problem.why)
  }
  const dated = "{clock.today().to_text()} {line}\n"
  match files.write_text(name: "journal.txt", text: "{before}{dated}") {
    FileError as problem => fail NotSaved(problem.why)
  }
}

test dated {
  const files = system.Files.mock()
  const clock = system.Clock.mock()
  add(files, clock, line: "Planted beans.")
  files.read_text("journal.txt") == "2000-01-01 Planted beans.\n"
}

test kept {
  const files = system.Files.mock(["journal.txt": "1999-12-31 Bought seeds.\n"])
  const clock = system.Clock.mock(now: Time.read("2027-03-04T09:00:00Z"))
  add(files, clock, line: "Planted beans.")
  files.read_text("journal.txt").lines() == [
    "1999-12-31 Bought seeds.",
    "2027-03-04 Planted beans.",
  ]
}

test says_full: add(
  files: system.Files.mock(full: true),
  clock: system.Clock.mock(),
  line: "Planted beans.",
) fails NotSaved

fn run(terminal: system.Terminal, files: system.Files, clock: system.Clock)
  fails NotSaved
{
  try add(files, clock, line: "Planted beans.")
  terminal.print("Saved.")
}

fn main(terminal: system.Terminal, files: system.Files, clock: system.Clock)
  exits 1
{
  match run(terminal, files, clock) {
    NotSaved as problem => system.exit(1, saying: problem.message)
  }
}
