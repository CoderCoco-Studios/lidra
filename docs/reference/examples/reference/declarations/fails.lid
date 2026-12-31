goal Fails "Show fails lists that do not match the code."

module Fails for Fails

error TooFar "That is too far."

error Closed "The desk is closed."

fn listed(days: Int) -> Int fails TooFar { days }

fn unlisted(days: Int) -> Int {
  if days > 30 { fail TooFar }
  days
}

fn doubled(days: Int) -> Int fails Closed, Closed {
  if days < 0 { fail Closed }
  days
}

fn any(days: Int) -> Int fails Error { days }
