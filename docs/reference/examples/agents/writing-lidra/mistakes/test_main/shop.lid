module Shop "Sell tea."

fn main(terminal: system.Terminal) { terminal.print("tea") }
test main(system.Terminal.mock()) == 0
