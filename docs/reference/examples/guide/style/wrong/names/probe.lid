goal probe "Probe names."
  rule TopFee "One book never costs more than 5."

module Probe for probe

type loan {
  Days: Int
}

type kind = book | Film

error tooMany "Too many."

const MaxFee = 5

fn Fee(Days: Int) -> Int
  keeps TopFee
{
  const Rate = 1
  (Rate * Days).within(low: 0, high: MaxFee)
}
test TopFee: Fee(9) == 5
