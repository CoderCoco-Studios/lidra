goal Fees "Work out a late fee."

module Fees for Fees

fn fee(days: List<Int>) -> Int { days[3] * 25 }

fn main(terminal: Terminal) { terminal.print("{fee([1, 2])}") }
