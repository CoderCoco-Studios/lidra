goal Shop "Take orders for tea."

module Shop for Shop

fn main(terminal: Terminal) {
  var stock = ["tea": 3]
  stock["cake"] = 12
  stock["tea"] = (stock["tea"] else 0) + 1
  var names = ["Ann", "Bo"]
  names[1] = "Cy"
  names = names.add("Di")
  var seen = Set([1])
  seen = seen.add(2)
  const teas = stock["tea"] else 0
  const keys = stock.keys().join(" ")
  terminal.print("{keys} {teas}")
  terminal.print(names.join(" "))
  terminal.print("{seen.count}")
  stock = stock.remove("tea")
  terminal.print("{stock.count}")
}
