goal Texts "Show each element that shows words."

app Texts for Texts
  state opened: Bool = false

action open_terms() { opened = true }

view Front(texts: Texts) {
  Page(title: "Words") {
    Column(gap: Small) {
      Words("Plain words")
      Words("Strong words", tone: Strong)
      Words("Quiet words", tone: Quiet)
      Words("Danger words", tone: Danger)
      Readout(label: "Total", words: "42")
      Prose([
        Plain("Read "),
        Styled(words: "all of", look: [Weight(Bold)]),
        Plain(" "),
        Link(words: "the terms", press: open_terms()),
        Plain(" first."),
      ])
      Progress(label: "Uploading", part: Some(0.4))
      Progress(label: "Waiting")
      if texts.opened { Words("The terms are open.") }
    }
  }
}

fn main(screen: Screen) { screen.run(Front) }

test Front(Texts()).read() == [
  "Words",
  "Plain words",
  "Strong words",
  "Quiet words",
  "Danger words",
  "Total: 42",
  "Read all of the terms first.",
  "the terms",
  "Uploading: 40%",
  "Waiting",
]
test doing [Press("the terms")] shows ["The terms are open."]
