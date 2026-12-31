goal Shop "Take orders for tea."

module Shop for Shop

type Line {
  item: Text
  count: Int
}

fn main(terminal: Terminal) {
  const line = Line(item: "tea", count: 1)
  line.count = 2
  terminal.print("{line.count}")
}
