goal Tally "Count visitors by name."

app Tally for Tally
  state count: Int = 0
  state names: List<Text> = []

action add(name: Text) {
  count += 1
  names = names.add(name)
}

view Card(title: Text, body: View) {
  Column {
    Words(title)
    body
  }
}

view Front(tally: Tally) {
  state open: Bool = false
  state typed: Text = ""
  action flip() { open = not open }
  action keep(text: Text) { typed = text }
  action send() -> Action {
    const name = typed
    typed = ""
    add(name)
  }

  const shown = "Count: {tally.count}"
  Card(title: "Visitors") {
    Words(shown)
    Field(label: "Name", text: typed, change: Some(keep), enter: Some(send()))
    Button(label: "Names", press: flip())
    if open {
      for name in tally.names keyed name { Words(name) }
    }
  }
}

fn main(screen: Screen) { screen.run(Front) }

test after [add("Ann")] count == 1
test doing [
  Type(into: "Name", text: "Bo"),
  Enter("Name"),
  Press("Names"),
] shows ["Count: 1", "Bo"]
