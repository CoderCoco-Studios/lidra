goal Unknown "Show keeps with a name that is not there."
  rule top_fee "One book never costs more than 5."

module Unknown for Unknown

fn fee(days: Int) -> Int
  keeps top_fe
{
  if days > 5 { 5 } else { days }
}
test top_fee: fee(9) == 5
