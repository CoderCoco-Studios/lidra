goal Fees "Work out a late fee."

module Fees for Fees

error NoDays "A loan lasts a day or more."

fn fee(days: Int) -> Int fails NoDays {
  if days < 1 { fail NoDays }
  days * 25
}

fn two() -> Int { fee(2) }
test two() == 50
