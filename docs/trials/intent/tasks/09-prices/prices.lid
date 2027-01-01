module Prices "Work out the price on the shelf."
  rule not_at_a_loss "Nothing is sold for less than it cost us, whatever is taken off. The law here forbids it."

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

fn on_sale(item: Item, percent: Decimal) -> Decimal
  keeps not_at_a_loss
{
  const lower = item.price * (100 - percent) / 100
  most(a: lower, b: item.cost).round(2)
}
test not_at_a_loss: on_sale(
  item: Item(name: "cup", cost: 5, price: 8),
  percent: 25,
) == 6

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

fn run(terminal: system.Terminal, settings: system.Settings)
  fails NoSuchThing, BadPercent
{
  const item = try find(settings.words.first() else "")
  const percent = try percent_of(settings.words[1] else "0")
  const price = on_sale(item, percent)
  terminal.print("{item.name}: {price.to_text(places: 2)}")
}

fn main(terminal: system.Terminal, settings: system.Settings) exits 1 {
  match run(terminal, settings) {
    NoSuchThing | BadPercent as problem => system.exit(
      1,
      saying: problem.message,
    )
  }
}
