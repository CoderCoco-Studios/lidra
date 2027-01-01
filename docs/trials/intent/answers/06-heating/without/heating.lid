goal Heating "Keep a holiday house at the right temperature."
  rule off_while_away "While nobody is there, the heater is off."
  rule back_as_before "Coming back restores the temperature wanted before leaving."
  choice want_while_away "A temperature wanted while away waits for `back`. Heating at once lost: only `back` ends an absence."

app Heating for Heating
  state wanted: Decimal = 18
  state now: Decimal = 18
  state owners: Owners = Home

type Owners = Home | Away

error NotUnderstood "Type: want <degrees>, now <degrees>, leave or back."

action want(degrees: Decimal)
  keeps want_while_away
{
  wanted = degrees.within(low: 5, high: 25)
}

action leave()
  keeps off_while_away
{
  owners = Away
}

action back()
  keeps back_as_before
{
  owners = Home
}

action measured(degrees: Decimal) { now = degrees }

fn number(text: Text) -> Decimal fails NotUnderstood {
  match Decimal(text) {
    degrees => degrees
    NotANumber => fail NotUnderstood
  }
}

fn read(line: Text) -> Action fails NotUnderstood {
  match line {
    "leave" => leave()
    "back" => back()
    "want {degrees}" => want(try number(degrees))
    "now {degrees}" => measured(try number(degrees))
    _ => fail NotUnderstood
  }
}

fn show(heating: Heating) -> Text
  keeps off_while_away
{
  if heating.owners is Home and heating.now < heating.wanted {
    "heater on"
  } else {
    "heater off"
  }
}

fn main(terminal: system.Terminal) { terminal.run(read, show) }

test after [want(-3)] wanted == 5
test typing ["want 20", "now 15", "now 21"] shows [
  "heater on",
  "heater on",
  "heater off",
]
test off_while_away: typing ["want 20", "leave", "now 12"] shows [
  "heater on",
  "heater off",
  "heater off",
]
test back_as_before: after [want(20), leave(), back()] wanted == 20
test typing ["want 20", "leave", "now 12", "back"] shows [
  "heater on",
  "heater off",
  "heater off",
  "heater on",
]
test want_while_away: typing ["leave", "want 22", "now 20", "back"] shows [
  "heater off",
  "heater off",
  "heater off",
  "heater on",
]
