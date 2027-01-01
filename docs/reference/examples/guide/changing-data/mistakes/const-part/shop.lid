module Shop "Take orders for tea."

type Line {
  item: Text
  count: Int
}

fn main(terminal: system.Terminal) {
  const line = Line(item: "tea", count: 1)
  line.count = 2
  terminal.print("{line.count}")
}
