app Counter "Count."
  state count: Int = 0

import limit from Limits

action enter() { count += limit }

fn main(terminal: Terminal) { terminal.print("x") }
