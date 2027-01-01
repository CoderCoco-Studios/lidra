app Wrong "Show what the checker refuses."
  state title: Text = "Milk"

view Front(wrong: Wrong) {
  Column {
    Words(wrong.title, look: [Placed(across: End, down: Start)])
  }
}
test Front(Wrong()).read() == ["Milk"]
test doing [] shows ["Milk"]

fn main(screen: system.Screen) { screen.run(Front) }
