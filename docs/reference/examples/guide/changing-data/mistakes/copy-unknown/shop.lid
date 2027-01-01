module Shop "Take orders for tea."

type Line {
  item: Text
  count: Int
}

fn main(terminal: system.Terminal) {
  const line = Line(item: "tea", count: 1)
  terminal.print("{line.copy(size: 2).count}")
}
