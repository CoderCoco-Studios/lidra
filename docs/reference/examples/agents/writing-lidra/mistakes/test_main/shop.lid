module Shop "Sell tea."

fn main(terminal: Terminal) { terminal.print("tea") }
test main(Terminal.mock()) == 0
