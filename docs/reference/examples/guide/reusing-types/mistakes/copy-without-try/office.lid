module Office "Keep the paperwork of a small office."

type Dated {
  made: Int
  changed: Int
  rule in_order "Nothing changes before it is made." { changed >= made }
}

type Invoice {
  include Dated
  total: Int
}

fn touch<T: Dated>(item: T, today: Int) -> T { item.copy(changed: today) }

fn main(terminal: system.Terminal) {
  const invoice = Invoice(made: 1, changed: 1, total: 3)
  terminal.print("{touch(item: invoice, today: 2).total}")
}
