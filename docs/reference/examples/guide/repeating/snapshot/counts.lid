goal Counts "Add up what a tea shop sold."

module Counts for Counts

fn main(terminal: Terminal) {
  var names = ["Ann", "Bo"]
  for name in names { names = names.add("{name} again") }
  terminal.print(names.join(", "))
}
