goal Borrowed "Show keeps of a reason that stands on another function."

module Borrowed for Borrowed

fn fee(days: Int) -> Int
  rule top_fee "One book never costs more than 5."
{
  if days > 5 { 5 } else { days }
}
test top_fee: fee(9) == 5

fn fees(days: Int, books: Int) -> Int
  keeps top_fee
{
  fee(days) * books
}
test fees(days: 9, books: 2) == 10
