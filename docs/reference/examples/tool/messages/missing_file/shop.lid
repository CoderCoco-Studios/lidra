module Shop "Sell paint."

import price from Prices

fn main(terminal: system.Terminal) { terminal.print("{price(2)}") }
