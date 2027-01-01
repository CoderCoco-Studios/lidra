module Tea "Tell people what their tea costs."

fn price(tea: Decimal, count: Int) -> Decimal { tea * count }

fn main(terminal: system.Terminal) {
  terminal.print("{price(count: 2, tea: 2.50)}")
}
