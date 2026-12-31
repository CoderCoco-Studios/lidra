goal Bill "Print what a customer owes."

module Bill for Bill

import total, Line from Orders

fn owed(lines: List<Line>) -> Text {
  "You owe {total(lines).to_text(places: 2)}."
}
test owed([Line(name: "tea", cost: 2.50)]) == "You owe 2.50."

fn main(terminal: Terminal) {
  terminal.print(owed([Line(name: "tea", cost: 2.50)]))
}
