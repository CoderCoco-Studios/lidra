goal Invoices "Show who should be reminded to pay, longest waiting first."
  rule reminded_once "Nobody is reminded again within a week."
  choice parts "What papers share is a part that each includes. One big Paper type lost: most of its fields would be empty."

module Invoices for Invoices

type Dated {
  made: Date
  touched: Option<Date>
  rule in_order "Nothing is touched before it is made." {
    (touched else made) >= made
  }
}

type Invoice keeps parts {
  include Dated
  customer: Text
  total: Decimal
  rule asks "An invoice asks for something." { total > 0 }
}

type Letter keeps parts {
  include Dated
  words: Text
}

fn age<T: Dated>(paper: T, today: Date) -> Int {
  today.days_since(paper.touched else paper.made)
}

fn touch<T: Dated>(paper: T, today: Date) -> T fails T {
  try paper.copy(touched: Some(today))
}

fn waiting(papers: List<Invoice>, today: Date) -> List<Invoice>
  keeps reminded_once
{
  papers.filter(fn(invoice) { age(paper: invoice, today) > 7 }).sorted_by_each([
    falling(fn(invoice) { age(paper: invoice, today) }),
    falling(fn(invoice) { invoice.total }),
    rising(fn(invoice) { invoice.customer }),
  ])
}

fn day(number: Int) -> Date {
  Date(year: 2026, month: 3, day: 1).add_days(number)
}

const invoices = [
  Invoice(made: day(0), touched: None, customer: "Bo", total: 20),
  Invoice(made: day(0), touched: None, customer: "Al", total: 20),
  Invoice(made: day(0), touched: None, customer: "Cy", total: 90),
  Invoice(made: day(0), touched: Some(day(12)), customer: "Di", total: 500),
]

test waiting(papers: invoices, today: day(14)).map(fn(invoice) {
  invoice.customer
}) == ["Cy", "Al", "Bo"]

test reminded_once {
  const reminded = invoices.map(fn(invoice) {
    try touch(paper: invoice, today: day(14))
  })
  waiting(papers: reminded, today: day(21)).is_empty()
}

test parts {
  const letter = Letter(made: day(0), touched: None, words: "Dear Cy")
  age(paper: letter, today: day(3)) == 3
}

test touch(
  paper: Dated(made: day(5), touched: None),
  today: day(4),
) fails Dated.in_order

fn main(terminal: Terminal) {
  for invoice in waiting(papers: invoices, today: day(14)) {
    terminal.print("{invoice.customer} owes {invoice.total.to_text(places: 2)}")
  }
}
