app Wrong "Show what the checker refuses."
  state names: List<Text> = ["Ada"]

view Front(wrong: Wrong) { Show(files: 1) }
view Show(screen: system.Screen) { Words("x") }

fn main(screen: system.Screen) { screen.run(Front) }
