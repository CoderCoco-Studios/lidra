goal Fees "Tell a library what each reader owes for late books."

module Fees for Fees

const most_per_book = 5
  choice five "The fee readers accepted. Ten lost: people stopped coming."

type Days: Int "How many days late a book is."
  choice whole "Whole days. Hours lost: the desk writes only dates."
  rule not_negative "A book is never late by less than nothing." { value >= 0 }

type Loan
  goal "One book that one reader took home."
  rule has_reader "Every loan names its reader."
{
  reader: Text
  late: Days
}

fn fee(days: Int) -> Decimal
  goal "What one late book costs its reader."
  rule top_fee "One book never costs more than the most."
{
  const each = 0.25
    choice by_day "Counts whole days. Hours lost: the desk writes only dates."

  (each * days).within(low: 0, high: most_per_book)
}
test top_fee: fee(90) == 5
test has_reader: Loan(reader: "Ann", late: Days(2)).reader == "Ann"

fn main(terminal: Terminal) { terminal.print("{fee(3)}") }
