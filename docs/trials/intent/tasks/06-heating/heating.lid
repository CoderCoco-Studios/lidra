goal Heating "Keep a holiday house at the right temperature."
  rule pipes_safe "The heater always runs below 5 degrees, whatever was asked for. The pipes froze and burst in 2024."

app Heating for Heating
  state wanted: Decimal = 18
  state now: Decimal = 18

error NotUnderstood "Type: want <degrees> or now <degrees>."

action want(degrees: Decimal)
  keeps pipes_safe
{
  wanted = degrees.within(low: 5, high: 25)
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
    "want {degrees}" => want(try number(degrees))
    "now {degrees}" => measured(try number(degrees))
    _ => fail NotUnderstood
  }
}

fn show(heating: Heating) -> Text {
  if heating.now < heating.wanted { "heater on" } else { "heater off" }
}

fn main(terminal: Terminal) { terminal.run(read, show) }

test pipes_safe: after [want(-3)] wanted == 5
test typing ["want 20", "now 15", "now 21"] shows [
  "heater on",
  "heater on",
  "heater off",
]
