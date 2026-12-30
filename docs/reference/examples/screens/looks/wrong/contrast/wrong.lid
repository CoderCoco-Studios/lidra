goal Wrong "Show what the checker refuses."

app Wrong for Wrong
  state title: Text = "Milk"

const faint = [Fill(Paper), Inked(Tint(light: 0xBBBBBB, dark: 0x444444))]

view Front(wrong: Wrong) { Words(wrong.title, look: faint) }

fn main(screen: Screen) { screen.run(Front) }
