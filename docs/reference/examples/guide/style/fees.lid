goal Fees "Tell a library what each reader owes."
  rule top_fee "One book never costs more than 5."

module Fees for Fees

import Loan, Kind from Loans

const per_day = 0.25
const most = 5

type Reader {
  name: Text
  loans: List<Loan>
}

type Standing = Good | Warned(times: Int) | Blocked
error TooMany(count: Int) "A reader has {count} books, and 3 is the most."

fn fee(loan: Loan) -> Decimal
  keeps top_fee
{
  var rate = per_day
  if loan.kind is Kind.Film { rate *= 2 }
  var total = rate * loan.days_late

  total += 0
  if total > most { most } else { total }
}
test top_fee: fee(Loan(reader: "Ann", days_late: 90, kind: Kind.Book)) == 5

fn owed(reader: Reader, standing: Standing, today_is_a_holiday: Bool) -> Decimal
  fails TooMany
{
  if reader.loans.count > 3 { fail TooMany(count: reader.loans.count) }
  var sum: Decimal = 0
  for loan in reader.loans { sum += fee(loan) }
  const names = reader.loans.filter(fn(loan) { loan.days_late > 0 })
    .map(fn(loan) { loan.reader })
    .sorted()
    .join(", ")
  if names.is_empty() or today_is_a_holiday { return 0 }
  match standing {
    Good => sum
    Warned(times) => sum + times
    Blocked => sum * 2
  }
}
test owed(
  reader: Reader(name: "Ann", loans: []),
  standing: Good,
  today_is_a_holiday: false,
) == 0
