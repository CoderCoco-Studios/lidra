module Table "Show a constant that cannot be worked out."

const sizes = [3, 2, 1]

const share = 10.quotient(sizes.count - 3)

fn main(terminal: system.Terminal) { terminal.print("{share}") }
