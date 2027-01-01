goal Prices "Work out the price on the shelf."
  rule never_below_cost "Nothing is sold for less than it cost us, whatever comes off."
  choice coupon_last "The coupon comes off after the percentage. Before it lost: the customer would pay more."

module Prices for Prices

type Item {
  name: Text
  cost: Decimal
  price: Decimal
}

const items = [
  Item(name: "lamp", cost: 30, price: 50),
  Item(name: "rug", cost: 80, price: 90),
  Item(name: "vase", cost: 4, price: 20),
]

error NoSuchThing(name: Text) "We do not sell {name}."
error BadPercent(text: Text) "{text} is not a percentage."
error BadCoupon(text: Text) "{text} is not a coupon amount."

fn on_sale(item: Item, percent: Decimal, coupon: Decimal) -> Decimal
  keeps never_below_cost, coupon_last
{
  const lower = item.price * (100 - percent) / 100
  most(a: lower - coupon, b: item.cost).round(2)
}
test on_sale(
  item: Item(name: "cup", cost: 5, price: 8),
  percent: 25,
  coupon: 0,
) == 6
test never_below_cost: on_sale(
  item: Item(name: "cup", cost: 5, price: 8),
  percent: 25,
  coupon: 3,
) == 5
test coupon_last: on_sale(
  item: Item(name: "lamp", cost: 30, price: 50),
  percent: 10,
  coupon: 5,
) == 40

fn find(name: Text) -> Item fails NoSuchThing {
  items.find(fn(item) { item.name == name }) else fail NoSuchThing(name)
}
test find("car") fails NoSuchThing("car")

fn percent_of(text: Text) -> Decimal fails BadPercent {
  match Decimal(text) {
    percent => percent
    NotANumber => fail BadPercent(text)
  }
}

fn coupon_of(text: Text) -> Decimal fails BadCoupon {
  match Decimal(text) {
    amount => amount
    NotANumber => fail BadCoupon(text)
  }
}
test coupon_of("five") fails BadCoupon("five")

fn run(terminal: system.Terminal, settings: system.Settings)
  fails NoSuchThing, BadPercent, BadCoupon
{
  const item = try find(settings.words.first() else "")
  const percent = try percent_of(settings.words[1] else "0")
  const coupon = try coupon_of(settings.words[2] else "0")
  const price = on_sale(item, percent, coupon)
  terminal.print("{item.name}: {price.to_text(places: 2)}")
}

fn main(terminal: system.Terminal, settings: system.Settings) exits 1 {
  match run(terminal, settings) {
    NoSuchThing | BadPercent | BadCoupon as problem => system.exit(1, saying: problem.message)
  }
}
