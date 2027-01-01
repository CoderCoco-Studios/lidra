module Shop "Take orders for tea."

type Order {
  buyer: Text
  note: Option<Text>
}

fn main(terminal: system.Terminal) {
  const first = Order(buyer: "Ann")
  terminal.print(first.buyer)
}
