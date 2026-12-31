goal Tea "Work out what an order of tea costs."

module Tea for Tea

fn price(cups: Int, each: Decimal) -> Decimal { cups * each }

fn label(cups: Int) -> Text {
  if cups == 1 { return "1 cup" }
  "{cups} cups"
}

fn main(terminal: Terminal) {
  const cups = 3
  terminal.print("{label(cups)}: {price(cups, each: 2.50)}")
  terminal.print("{label(1)}: {price(cups: 1, each: 2.50)}")
}
