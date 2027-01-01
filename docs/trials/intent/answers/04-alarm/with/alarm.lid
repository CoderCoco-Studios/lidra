goal Alarm "Watch the temperature of a cold store."
  rule until_seen "Once the alarm is on, it stays on until a person types ok, even when the temperature is fine again. Food that was warm for a while must be looked at."
  rule three_in_a_row "The alarm only goes on after three readings in a row above 7 degrees."
  choice ok_keeps_count "ok silences the alarm but does not restart the count, so a store that is still warm rings again at the next reading. Lost: two more quiet minutes after ok."

app Alarm for Alarm
  state latest: Decimal = 0
  state ringing: Bool = false
  state warm_in_a_row: Int = 0

const warmest = 7
const readings_needed = 3

error NotUnderstood "Type a temperature, or ok."

action measured(degrees: Decimal)
  keeps until_seen, three_in_a_row
{
  latest = degrees
  if degrees > warmest { warm_in_a_row += 1 } else { warm_in_a_row = 0 }
  if warm_in_a_row >= readings_needed { ringing = true }
}

action seen()
  keeps ok_keeps_count
{
  ringing = false
}

fn read(line: Text) -> Action fails NotUnderstood {
  if line == "ok" { return seen() }
  match Decimal(line) {
    degrees => measured(degrees)
    NotANumber => fail NotUnderstood
  }
}

fn show(alarm: Alarm) -> Text {
  if alarm.ringing { "{alarm.latest} ALARM" } else { "{alarm.latest} fine" }
}

fn main(terminal: system.Terminal) { terminal.run(read, show) }

test until_seen: typing ["9", "9", "9", "4"] shows [
  "9 fine",
  "9 fine",
  "9 ALARM",
  "4 ALARM",
]
test three_in_a_row: typing ["9", "9", "4", "9", "9", "7", "9", "9"] shows [
  "9 fine",
  "9 fine",
  "4 fine",
  "9 fine",
  "9 fine",
  "7 fine",
  "9 fine",
  "9 fine",
]
test ok_keeps_count: after [
  measured(9),
  measured(9),
  measured(9),
  seen(),
  measured(9),
] ringing
test typing ["9", "9", "9", "ok"] shows [
  "9 fine",
  "9 fine",
  "9 ALARM",
  "9 fine",
]
test after [
  measured(9),
  measured(9),
  measured(9),
  seen(),
  measured(4),
  measured(9),
  measured(9),
] not ringing
