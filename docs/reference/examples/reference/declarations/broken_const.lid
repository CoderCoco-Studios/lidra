goal BrokenConst "Show a value that breaks a rule while building."

module BrokenConst for BrokenConst

type Percent: Int "A share of 100."
  rule in_range "From 0 to 100." { value >= 0 and value <= 100 }

const full = Percent(150)
