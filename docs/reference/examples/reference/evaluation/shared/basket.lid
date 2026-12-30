goal Basket "Show that a failed call changes nothing."

module Basket for Basket

error Full(limit: Int) "The basket holds only {limit} things."

fn add(shared items: List<Text>, item: Text) fails Full {
  items = items.add(item)
  if items.count > 2 { fail Full(2) }
}

fn main(terminal: Terminal) {
  var basket = ["tea"]
  match add(items: shared basket, item: "milk") {
    Full as problem => terminal.print(problem.message)
  }
  terminal.print("{basket.count} after the first call")
  match add(items: shared basket, item: "cake") {
    Full as problem => terminal.print("{problem.message} Limit: {problem.limit}.")
  }
  terminal.print("{basket.count} after the second call")
}
