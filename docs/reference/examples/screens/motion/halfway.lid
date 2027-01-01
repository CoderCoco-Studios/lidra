app Halfway "Greet with words that fade as the page scrolls."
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

fn main(screen: system.Screen) { screen.run(Front) }
