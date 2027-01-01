app Wrong "Show what the checker refuses."
  state names: List<Text> = ["Ada"]

view Front(wrong: Wrong) {
  Column {
    for name in wrong.names { Words(name) }
  }
}

fn main(screen: system.Screen) { screen.run(Front) }
