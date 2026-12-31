goal Shop "Take orders for tea."

module Shop for Shop

type Line {
  item: Text
  count: Int
}

fn main(terminal: Terminal) {
  var line = Line(item: "tea", count: 1)
  line.count += 2
  line.count *= 3
  var totals = ["tea": 1]
  totals["tea"] = (totals["tea"] else 0) + 1
  const teas = totals["tea"] else 0
  terminal.print("{line.item} {line.count} {teas}")
}
