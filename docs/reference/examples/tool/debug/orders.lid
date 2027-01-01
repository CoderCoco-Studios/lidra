module Orders "Add up what a table ordered."

type Item {
  name: Text
  price: Decimal
}

fn total(items: List<Item>) -> Decimal {
  var sum: Decimal = 0
  for item in items { sum += item.price }
  sum
}
test total([Item(name: "Tea", price: 2.5)]) == 2.5

fn main(terminal: system.Terminal, settings: system.Settings) {
  const items = [
    Item(name: "Tea", price: 2.5),
    Item(name: "Scone", price: 3.05),
  ]
  const first = settings.words.first() else "nobody"
  terminal.print("{first} owes {total(items)}")
}
