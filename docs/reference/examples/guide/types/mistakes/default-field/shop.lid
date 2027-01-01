module Shop "Take orders for tea."

type Order {
  buyer: Text
  count: Int = 1
}

fn main(terminal: system.Terminal) {
  const first = Order("Ann")
  terminal.print(first.buyer)
}
