module Shop "Take orders for tea."

fn main(terminal: system.Terminal) {
  var names = ["Ann", "Bo"]
  names[5] = "Cy"
  terminal.print(names.join(", "))
}
