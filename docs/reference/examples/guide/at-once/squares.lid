module Squares "Square numbers, several at a time."
  rule in_order "Results come in the order of the list."

error TooLarge(n: Int) "{n} is too large to square here."

fn square(n: Int) -> Int fails TooLarge {
  if n > 1000 { fail TooLarge(n) }
  n * n
}

fn squares(numbers: List<Int>) -> List<Int> fails TooLarge
  keeps in_order
{
  try numbers.map_together(square, limit: 2)
}
test in_order: squares([4, 1, 3]) == [16, 1, 9]
test squares([1, 5000, 2, 9000]) fails TooLarge(5000)

fn run(terminal: system.Terminal) fails TooLarge {
  const all = try squares([1, 2, 3, 4])
  all.each_together(
    fn(n) { terminal.print("{n}") },
    limit: 1,
  )
  const doubled = all.change_each_together(fn(n) { n * 2 })
  terminal.print(doubled.map(fn(n) { "{n}" }).join(", "))
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    TooLarge as problem => system.exit(1, saying: problem.message)
  }
}
