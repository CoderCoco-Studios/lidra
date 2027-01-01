module Shop "Sell paint by the name of its shade."

import shade from lidra "ann/colors"

fn main(terminal: system.Terminal) { terminal.print(shade("moss")) }
