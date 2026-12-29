goal Alarm "Watch the temperature of a cold store."
  rule until_seen "Once the alarm is on, it stays on until a person types ok, even when the temperature is fine again. Food that was warm for a while must be looked at."

app Alarm for Alarm
  state latest: Decimal = 0
  state ringing: Bool = false

const warmest = 7

error NotUnderstood "Type a temperature, or ok."

action measured(degrees: Decimal)
  keeps until_seen
{
  latest = degrees
  if degrees > warmest { ringing = true }
}

action seen() { ringing = false }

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

fn main(terminal: Terminal) { terminal.run(read, show) }

test until_seen: typing ["4", "9"] shows ["4 fine", "9 ALARM"]
test typing ["9", "ok"] shows ["9 ALARM", "9 fine"]
