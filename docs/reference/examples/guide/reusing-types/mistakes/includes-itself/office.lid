module Office "Keep the paperwork of a small office."

type Dated {
  include Invoice
  made: Int
}

type Invoice {
  include Dated
  total: Int
}

fn main(terminal: system.Terminal) { terminal.print("x") }
