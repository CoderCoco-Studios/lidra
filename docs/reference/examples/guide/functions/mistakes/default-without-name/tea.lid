module Tea "Tell people what their tea costs."

fn price(tea: Decimal, count: Int = 1) -> Decimal { tea * count }

fn main(terminal: system.Terminal) { terminal.print("{price(2.50, 2)}") }
