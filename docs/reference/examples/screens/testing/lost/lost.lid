goal Lost "Count the umbrellas handed in."

app Lost for Lost
  state count: Int = 0

action more() { count += 1 }

view Front(lost: Lost) {
  Page(title: "Lost umbrellas") {
    Readout(label: "Count", words: "{lost.count}")
    Row(gap: Small) {
      Button(label: "More", press: more())
      Button(label: "More", press: more())
    }
  }
}

fn main(screen: Screen) { screen.run(Front) }

test doing [Press("Less")] shows ["Count: 0"]
test doing [Press("More")] shows ["Count: 1"]
test doing [Type(into: "Count", text: "3")] shows ["Count: 3"]
test doing [Back] shows ["Count: 0"]
test doing [Wait(2.seconds)] shows ["Count: 0"]
test doing [] shows ["Count: 1", "Lost umbrellas"]
