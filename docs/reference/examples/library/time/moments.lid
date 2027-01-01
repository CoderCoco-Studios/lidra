module Moments "Show what Time, Zone, LocalTime and ZonedTime do."

fn run(terminal: system.Terminal, clock: system.Clock)
  fails NotATime, NoSuchZone
{
  const start = try Time.read("2027-01-05T08:30:00Z")
  terminal.print(start.to_text())
  terminal.print((start + 90.minutes).to_text())
  terminal.print((start - 1.hours).to_text())
  const finish = try Time.read("2027-01-05T12:45:30+01:00")
  terminal.print(finish.to_text())
  terminal.print("{(finish - start).in_minutes()}")
  terminal.print("{start.unix_seconds()}")
  terminal.print(Time.from_unix(1.5).to_text())
  terminal.print(finish.rounded(to: 15.minutes).to_text())
  const paris = try clock.zone_of("Europe/Paris")
  terminal.print(paris.name)
  terminal.print(Zone.utc.name)
  terminal.print(Zone.fixed(hours: 5, minutes: 30).name)
  terminal.print(Zone.fixed(hours: -8).name)
  const local = start.at(paris)
  terminal.print(local.to_text())
  terminal.print(
    "{local.date.day} {local.time.hour} {local.time.minute} {local.time.second}",
  )
  terminal.print(local.at(Zone.utc).to_text())
  terminal.print(local.at(paris).to_text())
  const zoned = start.in_zone(paris)
  terminal.print(zoned.to_text())
  terminal.print(zoned.local().to_text())
  terminal.print(zoned.zone.name)
  terminal.print(zoned.time.to_text())
  const missing = LocalTime(
    date: Date(year: 2027, month: 3, day: 28),
    time: TimeOfDay(hour: 2, minute: 30),
  )
  terminal.print(missing.at(paris).at(paris).to_text())
  const twice = LocalTime(
    date: Date(year: 2027, month: 10, day: 31),
    time: TimeOfDay(hour: 2, minute: 30),
  )
  terminal.print(twice.at(paris).to_text())
  terminal.print(TimeOfDay(hour: 9, minute: 30).to_text())
  terminal.print(TimeOfDay(hour: 9, minute: 30, second: 1.5).to_text())
  terminal.print((try TimeOfDay.read("23:59:59")).to_text())
  terminal.print((try LocalTime.read("2027-01-05T09:30:00")).to_text())
  terminal.print((try ZonedTime.read("2027-01-05T09:30:00+01:00")).to_text())
  terminal.print((try ZonedTime.read("2027-01-05T09:30:00+01:00")).zone.name)
  match clock.zone_of("Mars/Olympus") {
    zone => terminal.print(zone.name)
    NoSuchZone(name) => terminal.print("no zone {name}")
  }
  if start < finish { terminal.print("start is earlier") }
}

fn main(terminal: system.Terminal, clock: system.Clock) exits 1 {
  match run(terminal, clock) {
    NotATime | NoSuchZone as problem => system.exit(1, saying: problem.message)
  }
}
