module Receipts2 "Hold a main of its own."

export fn total() -> Int { 1 }

fn main(terminal: system.Terminal) { terminal.print("{total()}") }
