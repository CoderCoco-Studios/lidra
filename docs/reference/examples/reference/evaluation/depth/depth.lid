goal Depth "Show how deep calls can go."

module Depth for Depth

recursive fn deep(n: Int) -> Int
  ends "At zero."
{
  if n == 0 { 0 } else { 1 + deep(n - 1) }
}

recursive fn count(n: Int, so_far: Int) -> Int
  ends "At zero."
{
  if n == 0 { so_far } else { count(n: n - 1, so_far: so_far + 1) }
}

fn main(terminal: Terminal) {
  terminal.print("{count(n: 50_000_000, so_far: 0)}")
  terminal.print("{deep(50_000_000)}")
}
