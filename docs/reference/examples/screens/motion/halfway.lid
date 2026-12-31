goal Halfway "Greet with words that fade as the page scrolls."

app Halfway for Halfway
  state name: Text = "you"

const look = [Tied(
  to: "Halfway",
  from: 0,
  end: 100,
  look: [Hidden, Hovered([Fade(0)])],
)]

view Front(halfway: Halfway) {
  Page(title: "Halfway") {
    Words("Hello {halfway.name}", look)
  }
}

fn main(screen: Screen) { screen.run(Front) }
