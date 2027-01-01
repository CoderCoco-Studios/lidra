module Shop "Take orders for tea."

fn main(terminal: system.Terminal) {
  var names = ["Ann", "Bo"]
  names.add("Cy")
  names = names.add("Di")
  terminal.print(names.join(", "))
}
