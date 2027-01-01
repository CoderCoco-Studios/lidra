app Wrong "Show what the checker refuses."
  state names: List<Text> = ["Ada"]

view Front(wrong: Wrong) {
  var total = 0
  for name in wrong.names keyed name { total += 1 }
  Words("{total}")
}

fn main(screen: system.Screen) { screen.run(Front) }
