module Shop "Take orders for tea."

type Cents: Int "Money, in whole cents."

fn main(terminal: system.Terminal) {
  const sum = Cents(250) + Cents(100)
  terminal.print("{sum.value}")
}
