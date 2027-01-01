app Wrong "Show what the checker refuses."
  state names: List<Text> = ["Ada"]

view front(wrong: Wrong) { Words("hello") }

fn main(screen: system.Screen) { screen.run(Front) }
