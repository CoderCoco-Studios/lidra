goal Wrong "Show what the checker refuses."

app Wrong for Wrong
  state names: List<Text> = ["Ada"]

fn title(words: Text) -> View { Words(words) }

view Front(wrong: Wrong) { title("{wrong.names.count}") }

fn main(screen: Screen) { screen.run(Front) }
