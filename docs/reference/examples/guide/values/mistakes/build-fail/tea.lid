module Tea "Tell people what their tea costs."

const zero = 0
const share = try 10 / zero

fn main(terminal: system.Terminal) { terminal.print("{share}") }
