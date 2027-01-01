module Tea "Tell people what their tea costs."

fn price(tea: Decimal) -> Decimal { tea }

fn price(tea: Decimal, count: Int) -> Decimal { tea * count }

fn main(terminal: Terminal) { terminal.print("{price(2.50)}") }
