app Wrong "Show what the checker refuses."
  state title: Text = "Milk"

const loud = [Fill(Accent), Pad(Small), Fill(Alert)]

view Front(wrong: Wrong) { Words(wrong.title, look: loud) }

fn main(screen: system.Screen) { screen.run(Front) }
