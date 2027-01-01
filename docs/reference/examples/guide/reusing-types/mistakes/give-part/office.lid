module Office "Keep the paperwork of a small office."

type Dated {
  made: Int
}

type Invoice {
  include Dated
  total: Decimal
}

fn made_on(item: Dated) -> Int { item.made }

fn main(terminal: system.Terminal) {
  const invoice = Invoice(made: 3, total: 120)
  terminal.print("{made_on(invoice)} {invoice.total}")
}
