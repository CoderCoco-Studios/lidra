goal Loud "Do the same work for every item of a list at once."

module Loud for Loud

fn main(terminal: Terminal) {
  const names = ["Ann", "Bo", "Mira"]
  names.each_together(fn(name) { terminal.print("Hello, {name}.") })
  const lengths = names.map_together(fn(name) { name.characters.count })
  terminal.print("{lengths.sum()} letters")
  var cells = [1, 2, 3, 4]
  cells = cells.change_each_together(fn(cell) { cell * cell })
  const shown = cells.map(fn(cell) { "{cell}" }).join(" ")
  terminal.print(shown)
}
