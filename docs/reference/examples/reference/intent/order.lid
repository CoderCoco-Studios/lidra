module Order "Show reasons after keeps."
  rule top_fee "One book never costs more than 5."

fn fee(days: Int) -> Int
  keeps top_fee
  choice whole_days "Counts whole days."
{
  if days > 5 { 5 } else { days }
}
