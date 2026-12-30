goal Shop "Add up what a basket costs."
  rule whole_basket "The total counts every item once."

module Shop for Shop

type Item {
  name: Text
  price: Decimal
}

fn total(items: List<Item>) -> Decimal
  keeps whole_basket
{
  var sum: Decimal = 0
  for item in items { sum += item.price }
  sum
}
test whole_basket: total([
  Item(name: "Tea", price: 2.5),
  Item(name: "Milk", price: 1.2),
]) == 3.7

fn main(terminal: Terminal) {
  const basket = [Item(name: "Tea", price: 2.5), Item(name: "Milk", price: 1.2)]
  terminal.print("Total: {total(basket)}")
}
