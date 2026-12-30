goal Wrong "Show what the checker refuses."

app Wrong for Wrong
  state title: Text = "Milk"

const pink = [Fill(Tint(light: 0x1FFFFFF, dark: 0))]

view Front(wrong: Wrong) { Words(wrong.title, look: pink) }

fn main(screen: Screen) { screen.run(Front) }
