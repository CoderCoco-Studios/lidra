goal Tea "Tell people what their tea costs."

module Tea for Tea

fn price(tea: Decimal, count: Int = 1) -> Decimal { tea * count }

fn label(cents: Int) -> Text { "{cents} cents" }

fn main(terminal: Terminal) {
  const tea = 2.50
  terminal.print("{price(tea, count: 2)}")
  terminal.print("{price(tea: 3.00, count: 2)}")
  terminal.print("{price(tea)}")
  terminal.print(label(250))
  const same = 0.1 + 0.2 == 0.3
  terminal.print(if same { "exact" } else { "not exact" })
}
