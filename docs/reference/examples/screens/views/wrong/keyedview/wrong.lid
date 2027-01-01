app Wrong "Show what the checker refuses."
  state names: List<Text> = ["Ada"]

view Front(wrong: Wrong) {
  Column {
    Words("{wrong.names.count}") keyed wrong.names.count
    Row(gap: Small) keyed 1 {
      Words("x")
    }
  }
}

fn main(screen: system.Screen) { screen.run(Front) }
