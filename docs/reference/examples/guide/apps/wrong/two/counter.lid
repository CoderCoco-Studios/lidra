app Counter "Count."
  state count: Int = 0

import limit from Limits

action enter() { count += limit }

fn main(terminal: system.Terminal) { terminal.print("x") }
