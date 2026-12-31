goal Tea "Tell people what their tea costs."

module Tea for Tea

fn price(tea: Decimal) -> Decimal { "{tea}" }

fn main(terminal: Terminal) { terminal.print("{price(2.50)}") }
