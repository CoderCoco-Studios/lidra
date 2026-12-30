goal Tea "Tell people what their tea costs."

module Tea for Tea

fn price(count: Int = 1, tea: Decimal) -> Decimal { tea * count }

fn main(terminal: Terminal) { terminal.print("{price(tea: 2.50)}") }
