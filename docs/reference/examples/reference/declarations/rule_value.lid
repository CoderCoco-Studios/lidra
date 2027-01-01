module RuleValue "Show a rule that does not give a Bool."

type Trip {
  from_day: Int
  to_day: Int
  rule length "A trip has a length." { to_day - from_day }
}
