app Wrong "Show what the checker refuses."
  state names: List<Text> = ["Ada"]

view Front(wrong: Wrong) -> View { Words("{wrong.names.count}") }

fn main(screen: system.Screen) { screen.run(Front) }
