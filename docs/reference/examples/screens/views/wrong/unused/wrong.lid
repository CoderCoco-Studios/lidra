app Wrong "Show what the checker refuses."
  state names: List<Text> = ["Ada"]

view Front(wrong: Wrong) {
  wrong.names.count
  Words("hello")
}

fn main(screen: Screen) { screen.run(Front) }
