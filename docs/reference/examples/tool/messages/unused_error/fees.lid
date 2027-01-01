module Fees "Work out a late fee."

error NoDays "A loan lasts a day or more."

fn fee(days: Int) -> Int fails NoDays { days * 25 }
test fee(2) == 50
