goal Wrong "Show what the checker refuses."

app Wrong for Wrong
  state names: List<Text> = ["Ada"]

view Front(wrong: Wrong) {
  Column() {
    Words("there")
  }
}

fn main(screen: Screen) { screen.run(Front) }
