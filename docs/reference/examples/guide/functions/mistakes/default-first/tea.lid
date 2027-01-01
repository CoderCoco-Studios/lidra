module Tea "Tell people what their tea costs."

fn price(count: Int = 1, tea: Decimal) -> Decimal { tea * count }

fn main(terminal: system.Terminal) { terminal.print("{price(tea: 2.50)}") }
