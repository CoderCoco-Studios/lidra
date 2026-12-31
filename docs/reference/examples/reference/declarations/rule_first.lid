goal RuleFirst "Show a field after a rule."

module RuleFirst for RuleFirst

type Trip {
  from_day: Int
  rule starts "A trip starts on day 1 or later." { from_day >= 1 }
  to_day: Int
}
