module Shop "Take orders for tea."

fn main(terminal: Terminal) {
  var totals = ["tea": 1]
  totals["tea"] += 1
  terminal.print("{totals.count}")
}
