goal Shop "Sell tea."

module Shop for Shop

fn main(terminal: Terminal) { terminal.print("tea") }
test main(Terminal.mock()) == 0
