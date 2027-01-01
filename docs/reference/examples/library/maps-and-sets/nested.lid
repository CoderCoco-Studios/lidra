module Nested "Show the bug of changing a part under a key that a map does not have."

fn main(terminal: system.Terminal) {
  var shelves = ["top": ["tea": 5]]
  shelves["top"]["milk"] = 2
  shelves["bottom"]["jam"] = 1
  terminal.print("{shelves.count}")
}
