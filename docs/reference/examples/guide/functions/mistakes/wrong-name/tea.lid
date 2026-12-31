goal Tea "Tell people what their tea costs."

module Tea for Tea

fn price(tea: Decimal, count: Int) -> Decimal { tea * count }

fn main(terminal: Terminal) { terminal.print("{price(tea: 2.50, cups: 2)}") }
