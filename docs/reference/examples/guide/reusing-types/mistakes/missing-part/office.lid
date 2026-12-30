goal Office "Keep the paperwork of a small office."

module Office for Office

type Dated {
  made: Int
}

type Addressed {
  city: Text
}

type Invoice {
  include Dated
  total: Decimal
}

fn label<T: Dated + Addressed>(item: T) -> Text { "{item.city}, {item.made}" }

fn main(terminal: Terminal) {
  const invoice = Invoice(made: 3, total: 120)
  terminal.print(label(invoice))
  terminal.print("{invoice.total}")
}
