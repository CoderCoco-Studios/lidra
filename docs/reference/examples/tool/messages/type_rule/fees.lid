goal Fees "Work out a late fee."
  rule whole_days "A loan lasts a day or more."

module Fees for Fees

type Days: Int
  keeps whole_days
{
  rule value >= 1
}

fn fee(days: Days) -> Int { days.value * 25 }
test whole_days: fee(Days(0)) == 0
