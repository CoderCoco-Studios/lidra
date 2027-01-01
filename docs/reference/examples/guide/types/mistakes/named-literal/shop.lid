module Shop "Take orders for tea."

type Cents: Int "Money, in whole cents."

fn total(price: Cents, count: Int) -> Cents { Cents(price.value * count) }

fn main(terminal: Terminal) {
  terminal.print("{total(price: 250, count: 2).value}")
}
