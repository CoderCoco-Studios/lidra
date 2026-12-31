goal Badge "Show a badge in several looks."

app Badge for Badge
  state name: Text = "Ada"

const white = Tint(light: 0xFFFFFF, dark: 0xFFFFFF)

const sunset = Blend(
  from: Tint(light: 0x7A1FA2, dark: 0x4A148C),
  end: Tint(light: 0x0B57D0, dark: 0x0D47A1),
  turn: 90,
)

const title = [
  Letter(Huge),
  Weight(Bold),
  Inked(white),
  Fill(sunset),
  Pad(Medium),
  Corner(16),
]

view Front(badge: Badge) {
  Page(title: "Badge") {
    Column(gap: Medium) {
      Words(badge.name, look: title)
      Words("Shown in a window only", look: [InTerminal([Hidden])])
      Words("Shown in a terminal only", look: [InWindow([Hidden])])
      Words(
        "Faded and turned",
        look: [Fade(0.6), Turn(-3), Shift(across: 8, down: 0)],
      )
      Words(
        "Sized",
        look: [Width(160), Height(48), Fill(Well), Edge(paint: Soft, wide: 1)],
      )
    }
  }
}

fn main(screen: Screen) { screen.run(Front) }

test Front(Badge()).read() == [
  "Badge",
  "Ada",
  "Shown in a window only",
  "Faded and turned",
  "Sized",
]
