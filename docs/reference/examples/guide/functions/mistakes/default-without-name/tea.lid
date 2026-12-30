goal Tea "Tell people what their tea costs."

module Tea for Tea

fn price(tea: Decimal, count: Int = 1) -> Decimal { tea * count }

fn main(terminal: Terminal) { terminal.print("{price(2.50, 2)}") }
