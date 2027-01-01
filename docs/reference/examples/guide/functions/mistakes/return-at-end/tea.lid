module Tea "Tell people what their tea costs."

fn price(tea: Decimal, count: Int) -> Decimal { return tea * count }

fn main(terminal: Terminal) { terminal.print("{price(tea: 2.50, count: 2)}") }
