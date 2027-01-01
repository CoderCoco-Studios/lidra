module Shop "Take orders for tea."

type Order {
  buyer: Text
}

fn main(terminal: system.Terminal) {
  const first = Order("Ann")
  terminal.print(first.name)
}
