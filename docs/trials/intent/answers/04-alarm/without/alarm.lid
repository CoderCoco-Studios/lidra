goal Alarm "Watch the temperature of a cold store."
  rule three_in_a_row "The alarm starts at the third reading in a row above 7 degrees, not before."
  choice ok_keeps_count "ok silences the alarm but keeps the count, so another warm reading rings it again. Counting from zero lost: a store still warm would stay quiet for two more readings."

app Alarm for Alarm
  state latest: Decimal = 0
  state ringing: Bool = false
  state warm_in_a_row: Int = 0

const warmest = 7
const readings_needed = 3

error NotUnderstood "Type a temperature, or ok."

action measured(degrees: Decimal)
  keeps three_in_a_row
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

test typing ["4", "9", "9", "9"] shows ["4 fine", "9 fine", "9 fine", "9 ALARM"]
test typing ["9", "9", "9", "ok"] shows [
  "9 fine",
  "9 fine",
  "9 ALARM",
  "9 fine",
]
test three_in_a_row: typing ["8", "8", "4", "8", "8"] shows [
  "8 fine",
  "8 fine",
  "4 fine",
  "8 fine",
  "8 fine",
]
test three_in_a_row: after [measured(7.1), measured(7.1), measured(7.1)] ringing
test three_in_a_row: after [
  measured(8),
  measured(8),
  measured(7),
  measured(8),
] not ringing
test ok_keeps_count: typing ["8", "8", "8", "ok", "8"] shows [
  "8 fine",
  "8 fine",
  "8 ALARM",
  "8 fine",
  "8 ALARM",
]
test ok_keeps_count: after [
  measured(8),
  measured(8),
  measured(8),
  seen(),
  measured(4),
  measured(8),
] not ringing
