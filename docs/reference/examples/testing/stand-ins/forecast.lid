module Forecast "Tell a person whether to take an umbrella."
  rule patient "A weather service that takes more than five seconds counts as no answer."
  rule honest "With no answer, the person is told so, and never given a guess."

const service = "https://weather.example.com/today"

fn advice(net: system.Network, clock: system.Clock) -> Text
  keeps patient, honest
{
  match clock.within(
    limit: 5.seconds,
    do: fn() { try net.get(service) },
  ) {
    "rain" => "Take an umbrella."
    _ => "Leave it at home."
    TooSlow => "The forecast took too long."
    NetworkError => "The forecast could not be reached."
  }
}

test advice(
  net: system.Network.mock([service: "rain"]),
  clock: system.Clock.mock(),
) == "Take an umbrella."
test advice(
  net: system.Network.mock([service: "sun"]),
  clock: system.Clock.mock(),
) == "Leave it at home."
test honest: advice(
  net: system.Network.mock(),
  clock: system.Clock.mock(),
) == "The forecast could not be reached."

test patient {
  const net = system.Network.mock(never_answers: [service])
  const clock = system.Clock.mock()
  const before = clock.now()
  advice(net, clock) == "The forecast took too long."
  clock.now() - before == 5.seconds
  net.asked().count == 1
}

fn main(terminal: system.Terminal, net: system.Network, clock: system.Clock) {
  terminal.print(advice(net, clock))
}
