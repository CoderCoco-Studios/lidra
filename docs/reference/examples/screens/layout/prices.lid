goal Prices "Show a price list in columns that line up."

app Prices for Prices
  state items: List<Item> = [
    Item(name: "Tea", about: "Green, loose", price: "4.50"),
    Item(name: "Coffee", about: "Beans, dark roast", price: "7.20"),
    Item(name: "Cocoa", about: "Unsweetened", price: "3.90"),
  ]

type Item {
  name: Text
  about: Text
  price: Text
}

view Front(prices: Prices) {
  Page(title: "Prices") {
    Grid(columns: [Fit, Share(1), Exactly(64)], gap: Small) {
      for item in prices.items keyed item.name {
        Words(item.name, tone: Strong)
        Words(item.about, tone: Quiet)
        Words(item.price)
      }
    }
  }
}

fn main(screen: Screen) { screen.run(Front) }
