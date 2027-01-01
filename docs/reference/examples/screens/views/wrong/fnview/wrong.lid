app Wrong "Show what the checker refuses."
  state names: List<Text> = ["Ada"]

fn title(words: Text) -> View { Words(words) }

view Front(wrong: Wrong) { title("{wrong.names.count}") }

fn main(screen: system.Screen) { screen.run(Front) }
