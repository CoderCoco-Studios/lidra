goal Counter "Count things, one press at a time."
  rule not_below_zero "The count never goes below zero."

app Counter for Counter on terminal, page, window
  state count: Int = 0

error AtZero "It is already zero."

action more() { count += 1 }

action less() fails AtZero
  keeps not_below_zero
{
  if count == 0 { fail AtZero }
  count -= 1
}

view Front(counter: Counter) {
  Page(title: "Counter") {
    Column(gap: Medium, look: [Fill(Panel), Pad(Medium), Corner(12)]) {
      Readout(label: "Count", words: "{counter.count}")
      Row(gap: Small) {
        Button(label: "Less", press: less())
        Button(label: "More", press: more(), tone: Strong)
      }
    }
  }
}

fn main(screen: Screen) { screen.run(Front) }

test doing [Press("More")] shows ["Count: 1"]
test not_below_zero: doing [Press("Less")] shows ["It is already zero."]
test {
  const screen = Screen.mock(steps: [Press("Less")])
  screen.run(Front)
  screen.drawn(columns: 40, rows: 8) == [
    "  Counter",
    "",
    "",
    "    Count: 0",
    "",
    "    [ Less ] [ More ]",
    "",
    " ! It is already zero.",
  ]
}
