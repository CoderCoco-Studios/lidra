goal Tally "Count visitors by name."

app Tally for Tally
  state names: List<Text> = []

action add(name: Text) { names = names.add(name) }

view Front(tally: Tally) {
  Button(label: "Add", press: add("Ann"))
  for name in tally.names { Words(name) }
}

fn main(screen: Screen) { screen.run(Front) }
