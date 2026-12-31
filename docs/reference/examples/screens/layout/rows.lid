goal Rows "Show how rows and columns share room."

app Rows for Rows
  state sent: Int = 0

action send() { sent += 1 }

const box = [Fill(Panel), Pad(Small)]

view Front(rows: Rows) {
  Page(title: "Rows") {
    Column(gap: Medium) {
      Row(gap: Small) {
        Words("Start", look: box)
        Words("Next", look: box)
      }
      Row(gap: Small) {
        Words("Fixed", look: box)
        Words("Takes the rest", look: [Like(box), Share(1)])
        Words("Fixed", look: box)
      }
      Row(gap: Small) {
        Words("One part", look: [Like(box), Share(1)])
        Words("Two parts", look: [Like(box), Share(2)])
      }
      Row(gap: Small, align: Middle) {
        Column(look: box) {
          Words("Three")
          Words("more")
          Words("lines")
        }
        Words("Middle")
        Button(label: "Send", press: send())
      }
      Row(gap: Small, wrap: true, look: [Width(240)]) {
        for word in [
          "apple",
          "banana",
          "cherry",
          "damson",
          "elder",
          "fig",
        ] keyed word { Words(word, look: box) }
      }
      Words("Sent {rows.sent}")
    }
  }
}

fn main(screen: Screen) { screen.run(Front) }
