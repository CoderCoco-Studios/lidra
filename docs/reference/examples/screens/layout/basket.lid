goal Basket "Show a long basket with the total always in sight."

app Basket for Basket
  state items: List<Text> = [
    "Apples",
    "Bread",
    "Cheese",
    "Dates",
    "Eggs",
    "Flour",
    "Grapes",
    "Honey",
  ]
  state paid: Bool = false

action pay() { paid = true }

view Front(basket: Basket) {
  Page(title: "Basket") {
    Scroll(label: Some("Items"), look: [Height(96)]) {
      Words("Today", look: [Stick(Top), Fill(Panel)])
      for item in basket.items keyed item { Words(item) }
    }
    Row(
      gap: Small,
      align: Middle,
      look: [Pinned(Bottom), Fill(Panel), Pad(Small)],
    ) {
      Words("{basket.items.count} items", look: [Share(1)])
      Button(
        label: if basket.paid { "Paid" } else { "Pay" },
        press: pay(),
        tone: Strong,
      )
    }
  }
}

fn main(screen: Screen) { screen.run(Front) }

test doing [Press("Pay")] shows ["Paid"]
