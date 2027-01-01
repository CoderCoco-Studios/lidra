module A "A."

import secret from B

fn main(terminal: system.Terminal) { terminal.print(secret()) }
