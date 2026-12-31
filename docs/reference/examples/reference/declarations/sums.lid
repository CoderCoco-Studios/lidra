goal Sums "Work out sums that are nested in each other."

module Sums for Sums

type Sum = Number(value: Decimal) | Both(left: Sum, right: Sum)

recursive fn worth(sum: Sum) -> Decimal
  goal "What a whole sum comes to."
  ends "At a number, which holds no other sum."
{
  match sum {
    Number(value) => value
    Both(left, right) => worth(left) + worth(right)
  }
}
test worth(Both(
  left: Number(1),
  right: Both(left: Number(2), right: Number(3.5)),
)) == 6.5

recursive fn even(count: Int) -> Bool
  ends "At zero."
{
  if count == 0 { true } else { odd(count - 1) }
}

recursive fn odd(count: Int) -> Bool {
  if count == 0 { false } else { even(count - 1) }
}

fn greet(terminal: Terminal)
  untested "It only prints, and a test of main covers the words."
{
  terminal.print("Sums")
}

fn main(terminal: Terminal) {
  greet(terminal)
  terminal.print("{worth(Both(left: Number(1), right: Number(2)))}")
  if even(10) and odd(7) { terminal.print("10 is even and 7 is odd") }
}
