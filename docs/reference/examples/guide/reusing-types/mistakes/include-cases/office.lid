goal Office "Keep the paperwork of a small office."

module Office for Office

type Payment = Cash | Card

type Invoice {
  include Payment
  total: Int
}

fn main(terminal: Terminal) { terminal.print("x") }
