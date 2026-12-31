goal Shop "Take orders for tea."

module Shop for Shop

type Order {
  buyer: Text
  note: Option<Text>
}

fn main(terminal: Terminal) {
  const first = Order(buyer: "Ann")
  terminal.print(first.buyer)
}
