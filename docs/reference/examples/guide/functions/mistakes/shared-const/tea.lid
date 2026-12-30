goal Tea "Tell people what their tea costs."

module Tea for Tea

fn add_line(shared basket: List<Text>, line: Text) { basket = basket.add(line) }

fn main(terminal: Terminal) {
  const mine = ["tea"]
  add_line(basket: shared mine, line: "cake")
  terminal.print(mine.join(", "))
}
