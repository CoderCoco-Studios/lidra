module Tea "Tell people what their tea costs."

fn price(tea: Decimal, count: Int) -> Decimal { tea }

fn main(terminal: system.Terminal) {
  terminal.print("{price(tea: 2.50, count: 2)}")
}
