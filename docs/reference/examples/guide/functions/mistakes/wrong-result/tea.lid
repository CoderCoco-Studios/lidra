module Tea "Tell people what their tea costs."

fn price(tea: Decimal) -> Decimal { "{tea}" }

fn main(terminal: system.Terminal) { terminal.print("{price(2.50)}") }
