module Greeter "Answer a greeting over HTTP, and say so in the terminal when it has waited long."
  rule polite "Every path gets an answer, and an unknown one gets 404."

fn answer(request: Request) -> Answer
  keeps polite
{
  const name = request.query["name"] else "you"
  match request.path {
    "/hello" => Answer.text("Hello, {name}!")
    _ => Answer.none()
  }
}

fn remind(terminal: system.Terminal, clock: system.Clock) {
  clock.wait(5.minutes)
  terminal.print("Still serving after five minutes.")
}

fn run(
  terminal: system.Terminal,
  net: system.Network,
  clock: system.Clock,
  settings: system.Settings,
)
  fails NetworkError
{
  if settings.words == ["--version"] {
    terminal.print("greeter 1")
    return
  }
  terminal.print("Serving.")
  together {
    try net.serve(port: 8080, answer)
    remind(terminal, clock)
  }
}

fn main(
  terminal: system.Terminal,
  net: system.Network,
  clock: system.Clock,
  settings: system.Settings,
)
  exits 1
{
  match run(terminal, net, clock, settings) {
    NetworkError as problem => system.exit(1, saying: problem.message)
  }
}
