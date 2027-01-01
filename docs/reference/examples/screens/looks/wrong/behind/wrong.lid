app Wrong "Show what the checker refuses."
  state title: Text = "Milk"

view Front(wrong: Wrong) {
  Column(look: [Fill(Tint(light: 0x202020, dark: 0xF0F0F0))]) {
    Words(wrong.title, look: [Inked(Ink)])
  }
}
test doing [] shows ["Milk"]

fn main(screen: system.Screen) { screen.run(Front) }
