goal Wrong "Show what the checker refuses."

app Wrong for Wrong
  state names: List<Text> = ["Ada"]

view Front(wrong: Wrong) { Show(files: 1) }
view Show(screen: Screen) { Words("x") }

fn main(screen: Screen) { screen.run(Front) }
