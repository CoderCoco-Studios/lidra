app Piggy "Keep count of pocket money, and still know it tomorrow."
  rule no_debt "Taking out more than there is changes nothing."
  rule shown_is_saved "A change that could not be saved is not made."
  state saved: Decimal = 0
  state moves: Int = 0
    choice counted "Counts every change. A full history lost: nobody reads it."

error NotEnough(saved: Decimal) "There is only {saved}."
error NotUnderstood "Type: put <amount> or take <amount>."
error DiskFull "There is no room to save."

action put(amount: Decimal) {
  saved += amount
  moves += 1
}

action take(amount: Decimal) fails NotEnough
  keeps no_debt
{
  moves += 1
  if amount > saved { fail NotEnough(saved) }
  saved -= amount
}

fn read(line: Text) -> Action fails NotUnderstood {
  match line {
    "put {amount}" => put(try number(amount))
    "take {amount}" => take(try number(amount))
    _ => fail NotUnderstood
  }
}

fn number(text: Text) -> Decimal fails NotUnderstood {
  match Decimal(text) {
    amount => amount
    NotANumber => fail NotUnderstood
  }
}

fn show(piggy: Piggy) -> Text {
  "Saved: {piggy.saved} after {piggy.moves} changes"
}

fn load(files: system.Files) -> Piggy fails FileError, BadJson {
  match files.read_text("piggy.json") {
    text => try Json.read(text)
    NoSuchFile => Piggy()
    FileError as problem => fail problem
  }
}

fn store(files: system.Files, piggy: Piggy) fails FileError {
  try files.write_text(name: "piggy.json", text: Json.write(piggy))
}

fn run(terminal: system.Terminal, files: system.Files)
  fails FileError, BadJson
{
  const here = files.inside(".")
  terminal.run(
    read,
    show,
    start: try load(here),
    save: fn(piggy) { try store(files: here, piggy) },
  )
}

fn main(terminal: system.Terminal, files: system.Files) exits 1 {
  match run(terminal, files) {
    FileError | BadJson as problem => system.exit(1, saying: problem.message)
  }
}

test after [put(5), take(2)] saved == 3
test no_debt: typing ["put 5", "take 9"] shows [
  "Saved: 5 after 1 changes",
  "There is only 5.",
]
test {
  const begun = Piggy(saved: 10)
  const later = begun.after(take(4))
  later.saved == 6 and later.moves == 1 and begun.saved == 10
}
test Piggy(saved: 1).after(take(4)) fails NotEnough(1)
test {
  const files = system.Files.mock([:])
  store(files, piggy: Piggy(saved: 2.5, moves: 3))
  load(files).saved == 2.5
}
test shown_is_saved {
  const terminal = system.Terminal.mock(typed: ["put 5", "take 1"])
  terminal.run(
    read,
    show,
    save: fn(_) { fail DiskFull },
  )
  terminal.printed() == ["There is no room to save.", "There is only 0."]
}
