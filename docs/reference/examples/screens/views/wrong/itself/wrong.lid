goal Wrong "Show what the checker refuses."

app Wrong for Wrong
  state names: List<Text> = ["Ada"]

view Front(wrong: Wrong) {
  Column {
    Nest(depth: wrong.names.count)
  }
}

view Nest(depth: Int) {
  Words("{depth}")
  Nest(depth: depth + 1)
}

fn main(screen: Screen) { screen.run(Front) }
