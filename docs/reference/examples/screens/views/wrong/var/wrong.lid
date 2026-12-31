goal Wrong "Show what the checker refuses."

app Wrong for Wrong
  state names: List<Text> = ["Ada"]

view Front(wrong: Wrong) {
  var total = 0
  for name in wrong.names keyed name { total += 1 }
  Words("{total}")
}

fn main(screen: Screen) { screen.run(Front) }
