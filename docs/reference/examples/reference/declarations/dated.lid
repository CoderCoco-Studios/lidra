goal Dated "Keep invoices and letters with their dates."

module Dated for Dated

type Dated {
  made: Int
  changed: Option<Int>
  rule in_order "Nothing changes before it is made." {
    (changed else made) >= made
  }
}

type Invoice {
  include Dated
  total: Decimal
  rule not_negative "An invoice is never below zero." { total >= 0 }
}

fn age<T: Dated>(item: T, today: Int) -> Int { today - item.made }

fn touch<T: Dated>(item: T, today: Int) -> T fails T {
  try item.copy(changed: Some(today))
}

fn main(terminal: Terminal) {
  const invoice = Invoice(made: 10, changed: None, total: 12.5)
  terminal.print("{age(item: invoice, today: 14)}")
  match touch(item: invoice, today: 3) {
    touched => terminal.print("{touched.total}")
    Invoice.in_order as problem => terminal.print(problem.message)
    Invoice.not_negative as problem => terminal.print(problem.message)
  }
}
