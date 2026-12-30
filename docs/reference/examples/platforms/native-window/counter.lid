goal Counter "Count things, one press at a time."

app Counter for Counter on native window, page
  state count: Int = 0

action more() { count += 1 }

view Front(counter: Counter) {
  Page(title: "Counter") {
    Column(gap: Medium) {
      Readout(label: "Count", words: "{counter.count}")
      Button(label: "More", press: more())
    }
  }
}

fn main(screen: Screen) { screen.run(Front) }

test doing [Press("More")] shows ["Count: 1"]
