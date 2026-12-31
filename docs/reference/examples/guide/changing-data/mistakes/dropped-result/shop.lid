goal Shop "Take orders for tea."

module Shop for Shop

fn main(terminal: Terminal) {
  var names = ["Ann", "Bo"]
  names.add("Cy")
  names = names.add("Di")
  terminal.print(names.join(", "))
}
