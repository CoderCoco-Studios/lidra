goal Wrong "Show what the checker refuses."

app Wrong for Wrong
  state names: List<Text> = ["Ada"]

view Front(wrong: Wrong) {
  Words("{wrong.names.count}") {
    Words("there")
  }
}

fn main(screen: Screen) { screen.run(Front) }
