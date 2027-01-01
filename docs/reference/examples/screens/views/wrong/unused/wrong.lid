app Wrong "Show what the checker refuses."
  state names: List<Text> = ["Ada"]

view Front(wrong: Wrong) {
  wrong.names.count
  Words("hello")
}

fn main(screen: system.Screen) { screen.run(Front) }
