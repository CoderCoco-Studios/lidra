module Counts "Add up what a tea shop sold."

fn main(terminal: system.Terminal) {
  var names = ["Ann", "Bo"]
  for name in names { names = names.add("{name} again") }
  terminal.print(names.join(", "))
}
