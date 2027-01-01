module Shop "Take orders for tea."

type Order {
  buyer: Text
}

fn main(terminal: Terminal) {
  const first = Order("Ann")
  terminal.print(first.name)
}
