goal Counts "Add up what a tea shop sold."

module Counts for Counts

fn main(terminal: Terminal) {
  const names = ["Ann", "Bo", "Cy"]
  const stock = ["tea": 3, "cake": 12]
  var letters = 0
  for name in names { letters += name.characters.count }
  terminal.print("{letters}")
  for at, name in names { terminal.print("{at}: {name}") }
  for item, count in stock { terminal.print("{item} x {count}") }
  for item in stock.keys() { terminal.print(item) }
  for n in 1 to 3 { terminal.print("{n}") }
  for n in 0 until names.count { terminal.print("{n}") }
  for letter in "tea".characters { terminal.print(letter) }
  for seen in Set([2, 1, 2]) { terminal.print("{seen}") }
}
