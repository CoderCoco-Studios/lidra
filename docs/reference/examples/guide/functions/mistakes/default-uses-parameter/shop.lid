module Shop "Take orders for tea."

fn price(tea: Decimal, count: Int = tea.round()) -> Decimal { tea * count }

fn main(terminal: system.Terminal) { terminal.print("{price(tea: 2)}") }
