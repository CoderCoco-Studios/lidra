app Wrong "Show what the checker refuses."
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

fn main(screen: system.Screen) { screen.run(Front) }
