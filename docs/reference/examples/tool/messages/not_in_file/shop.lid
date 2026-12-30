goal Shop "Sell paint by the name of its shade."

module Shop for Shop

import shade from lidra "ann/colors" for Shop

fn main(terminal: Terminal) { terminal.print(shade("moss")) }
