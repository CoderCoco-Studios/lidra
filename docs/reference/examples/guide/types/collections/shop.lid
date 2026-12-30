goal Shop "Take orders for tea."

module Shop for Shop

fn main(terminal: Terminal) {
  const names = ["Ann", "Bo"]
  const stock = ["tea": 3, "cake": 12]
  const seen = Set([1, 2, 2, 3])
  const note: Option<Text> = Some("no sugar")
  const first = names[0] else "nobody"
  const ninth = names[9] else "nobody"
  const teas = stock["tea"] else 0
  const said = note else "nothing"
  terminal.print("{names.count} {stock.count} {seen.count}")
  terminal.print("{first} {ninth} {teas} {said}")
}
