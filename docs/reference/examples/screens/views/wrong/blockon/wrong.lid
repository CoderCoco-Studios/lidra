app Wrong "Show what the checker refuses."
  state names: List<Text> = ["Ada"]

view Front(wrong: Wrong) {
  Words("{wrong.names.count}") {
    Words("there")
  }
}

fn main(screen: system.Screen) { screen.run(Front) }
