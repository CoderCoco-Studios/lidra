module Probe "Sum."

fn bump(shared seen: Int, by: Int) { seen += by }

export fn count(cells: List<Int>) -> Int {
  var seen = 0
  seen += 1
  together {
    bump(shared seen, by: cells.count)
    const top = cells.largest() else 0
  }
  seen + top
}
