app Wrong "Show what the checker refuses."
  state title: Text = "Milk"

const faint = [Fill(Paper), Inked(Tint(light: 0xBBBBBB, dark: 0x444444))]

view Front(wrong: Wrong) { Words(wrong.title, look: faint) }

fn main(screen: system.Screen) { screen.run(Front) }
