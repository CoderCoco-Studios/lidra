app Piggy "Keep count of pocket money."
  rule no_debt "Taking out more than there is changes nothing."
  state saved: Decimal = 0

error NotEnough(saved: Decimal) "There is only {saved}."
error NotUnderstood "Type: put <amount> or take <amount>."

action put(amount: Decimal) { saved += amount }

action take(amount: Decimal) fails NotEnough
  keeps no_debt
{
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

fn show(piggy: Piggy) -> Text { "Saved: {piggy.saved}" }

fn main(terminal: system.Terminal) { terminal.run(read, show) }

test no_debt: typing ["put 5", "take 9"] shows ["Saved: 5", "There is only 5."]
test {
  const terminal = system.Terminal.mock(typed: [
    "put 2",
    "",
    "spend 1",
    "take 1",
  ])
  terminal.run(read, show, start: Piggy(saved: 10))
  terminal.printed() == [
    "Saved: 12",
    "Type: put <amount> or take <amount>.",
    "Saved: 11",
  ]
}
test {
  const files = system.Files.mock()
  const terminal = system.Terminal.mock(typed: ["put 2", "take 5"])
  terminal.run(
    read,
    show,
    save: fn(piggy) {
      try files.write_text(name: "piggy.txt", text: "{piggy.saved}")
    },
  )
  files.read_text("piggy.txt") == "2"
  terminal.printed() == ["Saved: 2", "There is only 2."]
}
