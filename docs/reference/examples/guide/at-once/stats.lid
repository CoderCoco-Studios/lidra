goal Stats "Sum up a table of numbers, using every processor."
  rule same_answer "Working side by side gives the same answer as working in order."

module Stats for Stats

type Summary {
  sum: Int
  top: Int
  evens: Int
}

fn summary(cells: List<Int>) -> Summary
  keeps same_answer
{
  together {
    const sum = cells.sum()
    const top = cells.largest() else 0
    const evens = cells.filter(fn(n) { n.remainder(2) == 0 }).count
  }
  Summary(sum, top, evens)
}
test same_answer: summary([3, 8, 5, 2]) == Summary(sum: 18, top: 8, evens: 2)

fn main(terminal: Terminal) {
  const found = summary([3, 8, 5, 2])
  terminal.print("sum {found.sum}, top {found.top}, {found.evens} even")
}
