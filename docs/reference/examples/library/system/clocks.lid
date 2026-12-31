goal Clocks "Show what a Clock gives."

module Clocks for Clocks

fn greeting(clock: Clock) -> Text {
  const hour = clock.now().at(clock.zone()).time.hour
  if hour < 12 { "Good morning" } else { "Good afternoon" }
}
test greeting(Clock.mock()) == "Good afternoon"
test {
  const early = Time.read("2027-01-05T06:00:00Z")
  greeting(Clock.mock(now: early)) == "Good morning"
}
test {
  const early = Time.read("2027-01-05T06:00:00Z")
  greeting(Clock.mock(
    now: early,
    zone: Zone.fixed(hours: 8),
  )) == "Good afternoon"
}

fn slept(clock: Clock) -> Duration {
  const start = clock.now()
  clock.wait(3.hours)
  clock.now() - start
}
test slept(Clock.mock()) == 3.hours
test Clock.mock().now().to_text() == "2000-01-01T12:00:00Z"
test Clock.mock().today() == Date(year: 2000, month: 1, day: 1)
test Clock.mock().zone().name == "UTC"

fn slow_answer(clock: Clock) -> Text {
  clock.wait(1.minutes)
  "done"
}

fn patient(clock: Clock, limit: Duration) -> Text {
  match clock.within(
    limit,
    do: fn() { slow_answer(clock) },
  ) {
    answer => answer
    TooSlow as problem => problem.message
  }
}
test patient(clock: Clock.mock(), limit: 2.minutes) == "done"
test patient(
  clock: Clock.mock(),
  limit: 5.seconds,
) == "It took longer than its limit."

fn main(terminal: Terminal, clock: Clock) fails NoSuchZone {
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
