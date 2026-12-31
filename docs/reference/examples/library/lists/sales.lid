goal Sales "Report the sales of a day by product."

module Sales for Sales

type Sale {
  product: Text
  cups: Int
  price: Decimal
}

fn total(sales: List<Sale>) -> Decimal {
  sales.map(fn(sale) { sale.cups * sale.price }).sum()
}
test total([Sale(product: "tea", cups: 2, price: 2.5)]) == 5

fn main(terminal: Terminal) {
  const sales = [
    Sale(product: "tea", cups: 2, price: 2.5),
    Sale(product: "coffee", cups: 1, price: 3),
    Sale(product: "tea", cups: 3, price: 2.5),
    Sale(product: "cocoa", cups: 1, price: 3.2),
  ]
  const large = sales.filter(fn(sale) { sale.cups > 1 })
  terminal.print("{sales.count} sales, {large.count} of more than one cup.")
  terminal.print("Total: {total(sales).to_text(places: 2)}")
  for product, its in sales.grouped_by(fn(sale) { sale.product }) {
    const cups = its.map(fn(sale) { sale.cups }).sum()
    terminal.print("{product}: {cups} cups, {total(its).to_text(places: 2)}")
  }
  const names = sales.map(fn(sale) { sale.product })
    .without_repeats()
    .sorted()
    .join(", ")
  terminal.print("Sold: {names}")
  if sales.find(fn(sale) { sale.price > 3 }) is Some(dear) {
    terminal.print("First above 3.00: {dear.product}")
  }
}
