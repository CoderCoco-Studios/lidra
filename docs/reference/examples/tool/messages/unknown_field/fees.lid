goal Fees "Work out a late fee."

module Fees for Fees

type Loan {
  reader: Text
  days: Int
}

fn fee(loan: Loan) -> Int { loan.day * 25 }
test fee(Loan(reader: "Ann", days: 2)) == 50
