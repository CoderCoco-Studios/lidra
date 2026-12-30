goal Cells "Count visits to the cells of a board from several tasks."
  rule every_visit "Every visit is counted exactly once."

module Cells for Cells

fn visits(size: Int, steps: List<Int>) -> List<Int>
  keeps every_visit
{
  var empty: List<Int> = []
  for _ in 0 until size { empty = empty.add(0) }
  const board = Locked(
    start: empty,
    why: "Any task may step on any cell, and the board is too big to copy.",
  )
  steps.each_together(fn(cell) {
    board.change_at(
      place: cell,
      by: fn(count) { count + 1 },
    )
  })
  board.value
}
test every_visit: visits(size: 3, steps: [0, 2, 2, 0, 2]) == [2, 0, 3]

fn main(terminal: Terminal) {
  const counted = visits(size: 3, steps: [0, 2, 2, 0, 2])
  terminal.print(counted.map(fn(n) { "{n}" }).join(" "))
}
