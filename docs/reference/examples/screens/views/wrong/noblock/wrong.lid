app Wrong "Show what the checker refuses."
  state names: List<Text> = ["Ada"]

view Front(wrong: Wrong) {
  Words("{wrong.names.count}")
  Column(gap: Small)
}

fn main(screen: Screen) { screen.run(Front) }
