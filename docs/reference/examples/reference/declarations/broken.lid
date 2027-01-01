module Broken "Show a value that breaks a rule while building."

type Percent: Int "A share of 100."
  rule in_range "From 0 to 100." { value >= 0 and value <= 100 }

const full = Percent(150)

fn share(amount: Int) -> Percent { Percent(amount) }
