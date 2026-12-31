goal Shop "Take orders for tea."

module Shop for Shop

type Line {
  item: Text
  count: Int
}

fn main(terminal: Terminal) {
  const line = Line(item: "tea", count: 1)
  terminal.print("{line.copy(size: 2).count}")
}
