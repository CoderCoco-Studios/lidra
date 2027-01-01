module Shop "Take orders for tea."

type Cents: Int "Money, in whole cents."
type Grams: Int "The weight of loose tea."

fn total(price: Cents, count: Int) -> Cents { Cents(price.value * count) }

fn main(terminal: system.Terminal) {
  const bag = Grams(100)
  terminal.print("{total(price: bag, count: 2).value}")
}
