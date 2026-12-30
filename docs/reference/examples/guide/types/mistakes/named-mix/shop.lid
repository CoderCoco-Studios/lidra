goal Shop "Take orders for tea."

module Shop for Shop

type Cents: Int "Money, in whole cents."
type Grams: Int "The weight of loose tea."

fn total(price: Cents, count: Int) -> Cents { Cents(price.value * count) }

fn main(terminal: Terminal) {
  const bag = Grams(100)
  terminal.print("{total(price: bag, count: 2).value}")
}
