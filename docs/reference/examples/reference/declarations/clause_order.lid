goal ClauseOrder "Show clauses out of order."

module ClauseOrder for ClauseOrder

error TooFar "That is too far."

recursive fn down(count: Int) -> Int
  ends "At zero."
  fails TooFar
{
  if count > 99 { fail TooFar }
  if count == 0 { 0 } else { try down(count - 1) }
}
