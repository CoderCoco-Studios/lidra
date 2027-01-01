module Clocks "Show what a Clock gives."

fn greeting(clock: system.Clock) -> Text {
  const hour = clock.now().at(clock.zone()).time.hour
  if hour < 12 { "Good morning" } else { "Good afternoon" }
}
test greeting(system.Clock.mock()) == "Good afternoon"
test {
  const early = Time.read("2027-01-05T06:00:00Z")
  greeting(system.Clock.mock(now: early)) == "Good morning"
}
test {
  const early = Time.read("2027-01-05T06:00:00Z")
  greeting(system.Clock.mock(
    now: early,
    zone: Zone.fixed(hours: 8),
  )) == "Good afternoon"
}

fn slept(clock: system.Clock) -> Duration {
  const start = clock.now()
  clock.wait(3.hours)
  clock.now() - start
}
test slept(system.Clock.mock()) == 3.hours
test system.Clock.mock().now().to_text() == "2000-01-01T12:00:00Z"
test system.Clock.mock().today() == Date(year: 2000, month: 1, day: 1)
test system.Clock.mock().zone().name == "UTC"

fn slow_answer(clock: system.Clock) -> Text {
  clock.wait(1.minutes)
  "done"
}

fn patient(clock: system.Clock, limit: Duration) -> Text {
  match clock.within(
    limit,
    do: fn() { slow_answer(clock) },
  ) {
    answer => answer
    TooSlow as problem => problem.message
  }
}
test patient(clock: system.Clock.mock(), limit: 2.minutes) == "done"
test patient(
  clock: system.Clock.mock(),
  limit: 5.seconds,
) == "It took longer than its limit."

fn run(terminal: system.Terminal, clock: system.Clock) fails NoSuchZone {
  const before = clock.now()
  clock.wait(250.milliseconds)
  const took = clock.now() - before
  if took >= 250.milliseconds {
    terminal.print("Waited at least a quarter of a second.")
  }
  terminal.print(greeting(clock).characters.count.to_text())
  terminal.print(patient(clock, limit: 100.milliseconds))
  const paris = try clock.zone_of("Europe/Paris")
  terminal.print(paris.name)
}

fn main(terminal: system.Terminal, clock: system.Clock) exits 1 {
  match run(terminal, clock) {
    NoSuchZone as problem => system.exit(1, saying: problem.message)
  }
}
