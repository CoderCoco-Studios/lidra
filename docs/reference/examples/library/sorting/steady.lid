goal Steady "Show what a stable sort keeps and an unstable sort may give up."

module Steady for Steady

type Card {
  rank: Int
  name: Text
}

fn names(cards: List<Card>) -> Text {
  cards.map(fn(card) { card.name }).join(" ")
}

fn main(terminal: Terminal) {
  var cards: List<Card> = []
  for place, name in "a b c d e f g h i j k l m n o p q r s t".split(" ") {
    cards = cards.add(Card(rank: place.remainder(3), name))
  }
  terminal.print("As dealt:      {names(cards)}")
  const steady = cards.sorted_by(fn(card) { card.rank })
  const quick = cards.sorted_by(
    fn(card) { card.rank },
    stable: false,
  )
  terminal.print("Stable:        {names(steady)}")
  terminal.print("stable: false: {names(quick)}")
}
