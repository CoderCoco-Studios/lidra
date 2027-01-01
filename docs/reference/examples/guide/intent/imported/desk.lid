module Desk "Show a reader what they owe."

import fee from Fees

fn main(terminal: Terminal) { terminal.print("{fee(true)}") }
