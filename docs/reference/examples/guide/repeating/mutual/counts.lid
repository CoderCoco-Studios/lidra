goal Counts "Add up what a tea shop sold."

module Counts for Counts

recursive fn is_even(n: Int) -> Bool
  ends "At zero."
{
  if n == 0 { true } else { is_odd(n - 1) }
}

recursive fn is_odd(n: Int) -> Bool {
  if n == 0 { false } else { is_even(n - 1) }
}

fn main(terminal: Terminal) {
  terminal.print(if is_even(1_000_000) { "even" } else { "odd" })
}
