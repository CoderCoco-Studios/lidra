goal Heating "Keep a holiday house at the right temperature."
  rule pipes_safe "The heater always runs below 5 degrees, whatever was asked for. The pipes froze and burst in 2024."
  rule away_saves "While nobody is there, the heater runs only below 5 degrees."
  rule back_restores "Coming back brings the temperature that was wanted before leaving."
  choice away_frost "Leaving lowers the heating to 5 degrees. Switching it fully off lost: pipes freeze."
  choice want_keeps_away "Want while away sets the temperature for later. Only back ends being away."

app Heating for Heating
  state wanted: Decimal = 18
  state now: Decimal = 18
  state owners: Owners = Home

type Owners = Home | Away

const frost_limit = 5

error NotUnderstood "Type: want <degrees>, now <degrees>, leave or back."

action want(degrees: Decimal)
  keeps pipes_safe
{
  wanted = degrees.within(low: frost_limit, high: 25)
}

action measured(degrees: Decimal) { now = degrees }

action leave() { owners = Away }

action back()
  keeps back_restores
{
  owners = Home
}

fn number(text: Text) -> Decimal fails NotUnderstood {
  match Decimal(text) {
    degrees => degrees
    NotANumber => fail NotUnderstood
  }
}

fn read(line: Text) -> Action fails NotUnderstood {
  match line {
    "want {degrees}" => want(try number(degrees))
    "now {degrees}" => measured(try number(degrees))
    "leave" => leave()
    "back" => back()
    _ => fail NotUnderstood
  }
}

fn show(heating: Heating) -> Text
  keeps pipes_safe, away_saves
{
  const target = match heating.owners {
    Home => heating.wanted
    Away => frost_limit
  }
  if heating.now < target { "heater on" } else { "heater off" }
}

fn main(terminal: system.Terminal) { terminal.run(read, show) }

test pipes_safe: after [want(-3)] wanted == 5
test typing ["want 20", "now 15", "now 21"] shows [
  "heater on",
  "heater on",
  "heater off",
]
test pipes_safe: typing ["leave", "now 4"] shows ["heater off", "heater on"]
test away_saves: typing ["want 20", "leave", "now 5"] shows [
  "heater on",
  "heater off",
  "heater off",
]
test back_restores: typing ["want 20", "leave", "now 19", "back"] shows [
  "heater on",
  "heater off",
  "heater off",
  "heater on",
]
test typing ["want 20", "leave", "now 12", "back"] shows [
  "heater on",
  "heater off",
  "heater off",
  "heater on",
]
test typing ["want 22", "leave", "want 16", "now 10", "back", "now 17"] shows [
  "heater on",
  "heater off",
  "heater off",
  "heater off",
  "heater on",
  "heater off",
]
test away_frost: typing ["leave", "now 4"] shows ["heater off", "heater on"]
test want_keeps_away: typing ["leave", "want 20", "now 12", "back"] shows [
  "heater off",
  "heater off",
  "heater off",
  "heater on",
]
