goal Shop "Take orders for tea."

module Shop for Shop

type Order {
  buyer: Text
}

fn main(terminal: Terminal) {
  const first = Order("Ann")
  terminal.print(first.name)
}
