goal Fees "Work out a late fee."

module Fees for Fees

error NoDays "A loan lasts a day or more."

fn fee(days: Int) -> Int {
  if days < 1 { fail NoDays }
  days * 25
}
test fee(2) == 50
