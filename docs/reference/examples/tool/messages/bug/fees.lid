module Fees "Work out a late fee."

fn fee(days: List<Int>) -> Int { days[3] * 25 }

fn main(terminal: system.Terminal) { terminal.print("{fee([1, 2])}") }
