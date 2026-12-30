goal Office "Keep the paperwork of a small office."

module Office for Office

type Dated {
  made: Int
  rule after_start "Day numbers start at 1." { made >= 1 }
}

type Invoice {
  include Dated
  total: Decimal
  rule asks "An invoice asks for something." { total > 0 }
}

fn main(terminal: Terminal, settings: Settings) {
  const zero = settings.words.count
  match Invoice(made: zero, total: zero) {
    invoice => terminal.print("{invoice.total} {invoice.made}")
    Invoice.after_start as problem => terminal.print(problem.message)
    Invoice.asks as problem => terminal.print(problem.message)
  }
}
