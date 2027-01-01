module Timer "Remind a person after a while, and look things up on the way."

fn nap(clock: system.Clock) -> Duration {
  const before = clock.now()
  clock.wait(8.hours)
  clock.now() - before
}

test {
  const clock = system.Clock.mock(
    now: Time.read("2027-03-04T22:00:00Z"),
    zone: Zone.fixed(hours: 2),
  )
  nap(clock) == 8.hours
  clock.today() == Date(year: 2027, month: 3, day: 5)
}

fn echo(request: Request) -> Answer {
  if request.path == "/missing" { return Answer.none() }
  Answer.text("You asked for {request.path}")
}

test {
  const net = system.Network.mock(
    ["https://a.example.com/fixed": "always this"],
    by: echo,
  )
  net.get("https://a.example.com/fixed") == "always this"
  net.get("https://b.example.com/anything") == "You asked for /anything"
  net.asked().map(fn(request) { request.address }) == [
    "https://a.example.com/fixed",
    "https://b.example.com/anything",
  ]
}

test system.Network.mock(by: echo)
  .get("https://b.example.com/missing") fails NetworkError

test system.Network.mock()
  .get("https://nowhere.example.com") fails NetworkError(
  address: "https://nowhere.example.com",
  status: None,
  why: "nothing answers there",
)

fn main(terminal: system.Terminal, clock: system.Clock) {
  terminal.print("{nap(clock).value}")
}
