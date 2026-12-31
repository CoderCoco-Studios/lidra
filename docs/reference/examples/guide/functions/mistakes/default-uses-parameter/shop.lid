goal Shop "Take orders for tea."

module Shop for Shop

fn price(tea: Decimal, count: Int = tea.round()) -> Decimal { tea * count }

fn main(terminal: Terminal) { terminal.print("{price(tea: 2)}") }
