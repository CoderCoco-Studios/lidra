module Spans "Read how long something takes."
  rule minutes "1h 30m is 90 minutes."

import parse_duration from rust "humantime"

fn minutes(text: Text) -> Decimal fails RustError {
  const span = try parse_duration(text)
  span.in_minutes()
}

fn main(terminal: Terminal) fails RustError {
  const all = try minutes("1h 30m")
  terminal.print("{all} minutes")
}

test minutes: minutes("1h 30m") == 90
