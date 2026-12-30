goal Sums "Show how Lidra works out a line."

module Sums for Sums

fn main(terminal: Terminal) {
  const n = 7
  const total = 2 + 3 * 4
  const grouped = (2 + 3) * 4
  const negative = -n + 1
  const share = n / 2
  const left = 10 - 4 - 3
  terminal.print("{total} {grouped} {negative} {share} {left}")
  terminal.print(
    "{n.quotient(2)} {n.remainder(2)} {(-n).remainder(2)} {2.power(10)}",
  )
  const fair = (0 < n and n < 10) or n == 0
  const odd = not (n.remainder(2) == 0)
  terminal.print(if fair and odd { "fair and odd" } else { "not both" })
  terminal.print(if "apple" < "pear" and [1, 2] == [1, 2] {
    "ordered"
  } else {
    "not"
  })
}
