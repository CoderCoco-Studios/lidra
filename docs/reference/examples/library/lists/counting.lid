goal Counting "Show the ways to go through a list and a range."

module Counting for Counting

fn main(terminal: Terminal) {
  const names = ["Ann", "Bo", "Mira"]
  for name in names { terminal.print(name) }
  for place, name in names { terminal.print("{place}: {name}") }
  var sum = 0
  for n in 1 to 4 { sum += n }
  terminal.print("1 to 4 adds up to {sum}")
  var squares: List<Int> = []
  for n in 0 until 4 { squares = squares.add(n * n) }
  const shown = squares.map(fn(n) { "{n}" }).join(" ")
  terminal.print("0 until 4, squared: {shown}")
  for place in 0 until names.count {
    if names[place] is Some(name) {
      terminal.print("{place + 1} of {names.count}: {name}")
    }
  }
}
