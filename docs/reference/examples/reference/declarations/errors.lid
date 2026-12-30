goal Errors "Show errors as declarations and as values."

module Errors for Errors

error TooFar(days: Int, limit: Int) "{days} days is {days - limit} too many."

error Closed "The desk is closed."

fn checked(days: Int) -> Int fails TooFar, Closed {
  if days > 30 { fail TooFar(days, limit: 30) }
  if days < 0 { fail Closed }
  days
}
test checked(31) fails TooFar(days: 31, limit: 30)
test checked(3) == 3

fn main(terminal: Terminal) {
  const sample = TooFar(days: 45, limit: 30)
  terminal.print("{sample.days}: {sample.message}")
  match checked(-1) {
    days => terminal.print("{days}")
    TooFar(days, limit) => terminal.print("{days} of {limit}")
    Closed as problem => terminal.print(problem.message)
  }
}
