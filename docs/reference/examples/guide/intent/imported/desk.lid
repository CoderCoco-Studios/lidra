goal Desk "Show a reader what they owe."

module Desk for Desk

import fee from Fees

fn main(terminal: Terminal) { terminal.print("{fee(true)}") }
