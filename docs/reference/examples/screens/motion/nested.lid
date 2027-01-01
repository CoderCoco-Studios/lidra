app Nested "Greet with words that fade in."
  state name: Text = "you"

const look = [Entering([Fade(0), Entering([Fade(1)])])]

view Front(nested: Nested) {
  Page(title: "Nested") {
    Words("Hello {nested.name}", look)
  }
}

fn main(screen: system.Screen) { screen.run(Front) }
