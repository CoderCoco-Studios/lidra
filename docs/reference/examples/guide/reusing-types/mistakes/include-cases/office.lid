module Office "Keep the paperwork of a small office."

type Payment = Cash | Card

type Invoice {
  include Payment
  total: Int
}

fn main(terminal: system.Terminal) { terminal.print("x") }
