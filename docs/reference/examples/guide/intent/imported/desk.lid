module Desk "Show a reader what they owe."

import fee from Fees

fn main(terminal: system.Terminal) { terminal.print("{fee(true)}") }
