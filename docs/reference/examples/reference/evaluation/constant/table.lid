goal Table "Show a constant that cannot be worked out."

module Table for Table

const sizes = [3, 2, 1]

const share = 10.quotient(sizes.count - 3)

fn main(terminal: Terminal) { terminal.print("{share}") }
