app Town "Show a town and the place that is chosen in it."
  state chosen: Text = "Harbor"

view Card(title: Text, inside: View) {
  Column(gap: Small, look: [Fill(Panel), Pad(Medium), Corner(12)]) {
    Words(title, tone: Strong)
    inside
  }
}

view Front(town: Town) {
  Page(title: "Town") {
    Card(title: "Map") {
      Card(title: "Chosen") {
        Words(town.chosen)
      }
    }
  }
}

fn main(screen: system.Screen) { screen.run(Front) }

test Front(Town()).read() == ["Town", "Map", "Chosen", "Harbor"]
