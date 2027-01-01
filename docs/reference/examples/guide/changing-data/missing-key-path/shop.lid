module Shop "Take orders for tea."

type Shelf {
  count: Int
}

fn main(terminal: Terminal) {
  var shelves = ["tea": Shelf(count: 1)]
  shelves["cake"].count = 2
  terminal.print("{shelves.count}")
}
