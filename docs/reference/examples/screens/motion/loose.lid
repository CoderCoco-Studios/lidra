goal Loose "Count presses under words that fade as a list scrolls."

app Loose for Loose
  state count: Int = 0

action more() { count += 1 }

view Front(loose: Loose) {
  Page(title: "Loose") {
    Words(
      "Count: {loose.count}",
      look: [Tied(to: "List", from: 0, end: 100, look: [Fade(0.5)])],
    )
    Button(label: "More", press: more())
  }
}

fn main(screen: Screen) { screen.run(Front) }

test doing [Press("More")] shows ["Count: 1"]
