goal Wrong "Show what the checker refuses."

app Wrong for Wrong
  state names: List<Text> = ["Ada"]

view Front(wrong: Wrong) -> View { Words("{wrong.names.count}") }

fn main(screen: Screen) { screen.run(Front) }
