app Wrong "Show what the checker refuses."
  state names: List<Text> = ["Ada"]

view Front(wrong: Wrong) {
  Column() {
    Words("there")
  }
}

fn main(screen: system.Screen) { screen.run(Front) }
