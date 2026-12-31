goal Themed "Show an app in its own colors."

app Themed for Themed
  state count: Int = 0

action more() { count += 1 }

const ours = standard_theme().copy(
  panel: Tint(light: 0xF6F0F8, dark: 0x241B29),
  accent: Tint(light: 0x7A1FA2, dark: 0xE1BEE7),
)

view Front(themed: Themed) {
  Page(title: "Themed") {
    Column(gap: Small, look: [Fill(Panel), Pad(Medium), Corner(12)]) {
      Readout(label: "Count", words: "{themed.count}")
      Button(label: "More", press: more(), tone: Strong)
    }
  }
}

fn main(screen: Screen) { screen.run(Front, theme: ours) }

test ours.accent != standard_theme().accent
test doing [Press("More")] shows ["Count: 1"]
