module Loans "Tell a library what each reader owes."

fn double(days: Int) -> Int { days * 2 }

fn main(terminal: system.Terminal) {
  const d = try double(1)
  terminal.print("{d}")
}
