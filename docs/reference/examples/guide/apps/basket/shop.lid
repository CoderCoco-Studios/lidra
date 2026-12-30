goal Shop "Sell tea and cake from the terminal."

app Shop for Shop
  state basket: List<Line> = []

import Line, BasketFull, with_line, total from Baskets

error NotUnderstood "Type: tea or cake."

action add_line(line: Line) fails BasketFull {
  basket = try with_line(basket, line)
}

fn read(line: Text) -> Action fails NotUnderstood {
  match line {
    "tea" => add_line(Line(name: "Tea", price: 3))
    "cake" => add_line(Line(name: "Cake", price: 4.5))
    _ => fail NotUnderstood
  }
}

fn show(shop: Shop) -> Text {
  "{shop.basket.count} lines, {total(shop.basket)}"
}

fn main(terminal: Terminal) { terminal.run(read, show) }

test typing ["tea", "cake", "tea", "tea"] shows [
  "1 lines, 3",
  "2 lines, 7.5",
  "3 lines, 10.5",
  "A basket holds three lines at most.",
]
