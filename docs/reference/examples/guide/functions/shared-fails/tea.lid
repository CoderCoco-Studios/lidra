goal Tea "Tell people what their tea costs."

module Tea for Tea

error Full "The basket is full."

fn add_line(shared basket: List<Text>, line: Text) fails Full {
  basket = basket.add(line)
  if basket.count > 2 { fail Full }
}

fn main(terminal: Terminal) {
  var mine = ["tea", "milk"]
  match add_line(basket: shared mine, line: "cake") {
    Full as problem => terminal.print(problem.message)
  }
  terminal.print(mine.join(", "))
}
