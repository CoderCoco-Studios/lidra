goal Shop "Take orders for tea."

module Shop for Shop

fn main(terminal: Terminal) {
  var totals = ["tea": 1]
  totals["tea"] += 1
  terminal.print("{totals.count}")
}
