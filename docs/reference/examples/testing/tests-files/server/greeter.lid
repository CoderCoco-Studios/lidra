goal Greeter "Answer a greeting over HTTP, and say so in the terminal when it has waited long."
  rule polite "Every path gets an answer, and an unknown one gets 404."

module Greeter for Greeter

fn answer(request: Request) -> Answer
  keeps polite
{
  const name = request.query["name"] else "you"
  match request.path {
    "/hello" => Answer.text("Hello, {name}!")
    _ => Answer.none()
  }
}

fn remind(terminal: Terminal, clock: Clock) {
  clock.wait(5.minutes)
  terminal.print("Still serving after five minutes.")
}

fn main(terminal: Terminal, net: Network, clock: Clock, settings: Settings)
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
