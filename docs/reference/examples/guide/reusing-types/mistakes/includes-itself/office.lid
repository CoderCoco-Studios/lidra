goal Office "Keep the paperwork of a small office."

module Office for Office

type Dated {
  include Invoice
  made: Int
}

type Invoice {
  include Dated
  total: Int
}

fn main(terminal: Terminal) { terminal.print("x") }
