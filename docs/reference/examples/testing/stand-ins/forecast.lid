goal Forecast "Tell a person whether to take an umbrella."
  rule patient "A weather service that takes more than five seconds counts as no answer."
  rule honest "With no answer, the person is told so, and never given a guess."

module Forecast for Forecast

const service = "https://weather.example.com/today"

fn advice(net: Network, clock: Clock) -> Text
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
  net: Network.mock([service: "rain"]),
  clock: Clock.mock(),
) == "Take an umbrella."
test advice(
  net: Network.mock([service: "sun"]),
  clock: Clock.mock(),
) == "Leave it at home."
test honest: advice(
  net: Network.mock(),
  clock: Clock.mock(),
) == "The forecast could not be reached."

test patient {
  const net = Network.mock(never_answers: [service])
  const clock = Clock.mock()
  const before = clock.now()
  advice(net, clock) == "The forecast took too long."
  clock.now() - before == 5.seconds
  net.asked().count == 1
}

fn main(terminal: Terminal, net: Network, clock: Clock) {
  terminal.print(advice(net, clock))
}
