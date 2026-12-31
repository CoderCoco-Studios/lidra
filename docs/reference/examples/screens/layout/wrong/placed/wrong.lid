goal Wrong "Show what the checker refuses."

app Wrong for Wrong
  state title: Text = "Milk"

view Front(wrong: Wrong) {
  Column {
    Words(wrong.title, look: [Placed(across: End, down: Start)])
  }
}
test Front(Wrong()).read() == ["Milk"]
test doing [] shows ["Milk"]

fn main(screen: Screen) { screen.run(Front) }
