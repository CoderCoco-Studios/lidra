app Tally "Count visitors by name."
  state names: List<Text> = []

action add(name: Text) { names = names.add(name) }

view Front(tally: Tally) {
  Button(label: "Add", press: add("Ann"))
  for name in tally.names { Words(name) }
}

fn main(screen: system.Screen) { screen.run(Front) }
