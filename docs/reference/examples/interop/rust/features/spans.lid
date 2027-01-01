module Spans "Read how long something takes."
  rule minutes "1h 30m is 90 minutes."

import parse_duration from rust "humantime"

fn minutes(text: Text) -> Decimal fails RustError {
  const span = try parse_duration(text)
  span.in_minutes()
}

fn run(terminal: system.Terminal) fails RustError {
  const all = try minutes("1h 30m")
  terminal.print("{all} minutes")
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    RustError as problem => system.exit(1, saying: problem.message)
  }
}

test minutes: minutes("1h 30m") == 90
