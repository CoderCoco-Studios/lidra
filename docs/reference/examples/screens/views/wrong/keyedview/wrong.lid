goal Wrong "Show what the checker refuses."

app Wrong for Wrong
  state names: List<Text> = ["Ada"]

view Front(wrong: Wrong) {
  Column {
    Words("{wrong.names.count}") keyed wrong.names.count
    Row(gap: Small) keyed 1 {
      Words("x")
    }
  }
}

fn main(screen: Screen) { screen.run(Front) }
