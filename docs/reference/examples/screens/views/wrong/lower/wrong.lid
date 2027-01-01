app Wrong "Show what the checker refuses."
  state names: List<Text> = ["Ada"]

view front(wrong: Wrong) { Words("hello") }

fn main(screen: Screen) { screen.run(Front) }
