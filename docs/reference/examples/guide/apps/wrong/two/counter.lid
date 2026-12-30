goal Counter "Count."

app Counter for Counter
  state count: Int = 0

import limit from Limits

action enter() { count += limit }

fn main(terminal: Terminal) { terminal.print("x") }
