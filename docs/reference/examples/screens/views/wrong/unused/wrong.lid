goal Wrong "Show what the checker refuses."

app Wrong for Wrong
  state names: List<Text> = ["Ada"]

view Front(wrong: Wrong) {
  wrong.names.count
  Words("hello")
}

fn main(screen: Screen) { screen.run(Front) }
