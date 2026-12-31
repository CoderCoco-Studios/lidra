goal Shop "Take orders for tea."

module Shop for Shop

type Cents: Int "Money, in whole cents."
type Grams: Int "The weight of loose tea."

type Email: Text "Where a receipt goes."
  rule has_at "An email address has an @." { value.contains("@") }

type Percent: Int "A share of 100."
  rule in_range "From 0 to 100." { value >= 0 and value <= 100 }

fn total(price: Cents, count: Int) -> Cents { Cents(price.value * count) }

fn send(terminal: Terminal, typed: Text) {
  match Email(typed) {
    email => terminal.print("Sent to {email.value}")
    Email.has_at as problem => terminal.print(problem.message)
  }
}

fn main(terminal: Terminal) {
  const tea = Cents(250)
  const bag = Grams(100)
  const half = Percent(50)
  terminal.print("{total(price: tea, count: 2).value} {bag.value} {half.value}")
  terminal.print(if Cents(300) > tea { "dearer" } else { "cheaper" })
  send(terminal, typed: "ann@example.com")
  send(terminal, typed: "ann")
}
