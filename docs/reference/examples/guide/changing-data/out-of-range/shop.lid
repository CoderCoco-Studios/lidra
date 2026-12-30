goal Shop "Take orders for tea."

module Shop for Shop

fn main(terminal: Terminal) {
  var names = ["Ann", "Bo"]
  names[5] = "Cy"
  terminal.print(names.join(", "))
}
