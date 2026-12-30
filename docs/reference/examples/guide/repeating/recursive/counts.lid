goal Counts "Add up what a tea shop sold."

module Counts for Counts

type Sum = Number(value: Decimal) | Both(left: Sum, right: Sum)

recursive fn worth(sum: Sum) -> Decimal
  ends "At a number, which holds no other sum."
{
  match sum {
    Number(value) => value
    Both(left, right) => worth(left) + worth(right)
  }
}

recursive fn count_down(from: Int, so_far: Int) -> Int
  ends "At zero."
{
  if from <= 0 {
    so_far
  } else {
    count_down(from: from - 1, so_far: so_far + from)
  }
}

fn main(terminal: Terminal) {
  const sum = Both(
    left: Number(2),
    right: Both(left: Number(3), right: Number(4)),
  )
  terminal.print("{worth(sum)}")
  terminal.print("{count_down(from: 10_000_000, so_far: 0)}")
}
