module TwoMains "Show a second main."

import total from Receipts2

fn main(terminal: system.Terminal) { terminal.print("{total()}") }
