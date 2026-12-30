goal Result "Show results that do not fit."

module Result for Result

fn nothing() -> Int {}

fn silent() { 1 + 1 }

fn wrong() -> Int { "one" }

fn early(amount: Int) -> Int { return amount }

fn dropped(amount: Int) -> Int {
  amount + 1
  amount
}
