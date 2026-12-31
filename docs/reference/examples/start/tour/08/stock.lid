goal Stock "Count what is on the shelf."

module Stock for Stock

fn main(terminal: Terminal) {
  var shelf: Map<Text, Int> = ["tea": 4, "milk": 1]
  shelf["eggs"] = 12
  shelf["tea"] = (shelf["tea"] else 0) + 1
  const jam = shelf["jam"] else 0
  terminal.print("{jam} jam")
  for thing, count in shelf { terminal.print("{thing}: {count}") }
}
