app Wrong "Show what the checker refuses."
  state names: List<Text> = ["Ada"]

view Front(wrong: Wrong) {
  Column {
    for name in wrong.names.add("Ada") keyed name { Words(name) }
  }
}
test Front(Wrong()).read() == ["Ada"]

fn main(screen: system.Screen) { screen.run(Front) }
