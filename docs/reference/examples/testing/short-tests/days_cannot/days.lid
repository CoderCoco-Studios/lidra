module Days "Read how long a task takes, as a person types it."
  rule says_what "A line that is not understood is given back, so the person sees what was wrong."

error BadLine(line: Text) "Not a number of days: {line}"
error TooLong "A task takes at most 365 days."

fn read_days(line: Text) -> Int fails BadLine, TooLong
  keeps says_what
{
  const days = match Int(line.trimmed()) {
    n => n
    NotANumber => fail BadLine(line)
  }
  if days > 365 { fail TooLong }
  days
}
test share(days: 1, of: 3) fails TooLong
test says_what: read_days("soon") fails BadLine("soon")
test read_days("400") fails TooLong

fn share(days: Float, of: Float) -> Float { days / of }
test share(days: 1, of: 3).near(other: 0.333, within: 0.001)

fn run(terminal: system.Terminal) fails BadLine, TooLong {
  const days = try read_days("12")
  terminal.print("{days} days")
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    BadLine | TooLong as problem => system.exit(1, saying: problem.message)
  }
}
