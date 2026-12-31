goal Office "Keep the paperwork of a small office."

module Office for Office

type Dated {
  made: Date
  changed: Option<Date>
  rule in_order "Nothing changes before it is made." {
    (changed else made) >= made
  }
}

type Addressed {
  street: Text
  city: Text
}

type Invoice {
  include Dated
  total: Decimal
  rule asks "An invoice asks for something." { total > 0 }
}

type Letter {
  include Dated
  include Addressed
  greeting: Text
}

fn age<T: Dated>(item: T, today: Date) -> Int { today.days_since(item.made) }

fn touch<T: Dated>(item: T, today: Date) -> T fails T {
  try item.copy(changed: Some(today))
}

fn label<T: Dated + Addressed>(item: T) -> Text {
  "{item.city}, {item.made.year}"
}

const first = Date(year: 2026, month: 3, day: 1)
const tenth = Date(year: 2026, month: 3, day: 10)
const invoice = Invoice(made: tenth, changed: None, total: 120)

const letter = Letter(
  made: first,
  changed: None,
  street: "1 Mill Lane",
  city: "Leeds",
  greeting: "Dear Ann",
)

test age(item: invoice, today: tenth) == 0
test age(item: letter, today: tenth) == 9
test touch(item: invoice, today: first) fails Invoice.in_order

fn main(terminal: Terminal) {
  terminal.print("{invoice.made.day} {invoice.total} {letter.city}")
  terminal.print(
    "{age(item: invoice, today: tenth)} {age(item: letter, today: tenth)}",
  )
  terminal.print(label(letter))
  match touch(item: letter, today: tenth) {
    touched => terminal.print(
      "{touched.greeting}, changed after {age(item: touched, today: tenth)} days",
    )
    Letter.in_order as problem => terminal.print(problem.message)
  }
  match touch(item: invoice, today: first) {
    _ => terminal.print("changed")
    Invoice.in_order as problem => terminal.print(problem.message)
    Invoice.asks as problem => terminal.print(problem.message)
  }
}
