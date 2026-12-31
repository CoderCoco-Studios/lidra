goal Loans "Tell a library what each reader owes."

module Loans for Loans

fn double(days: Int) -> Int { days * 2 }

fn main(terminal: Terminal) {
  const d = try double(1)
  terminal.print("{d}")
}
