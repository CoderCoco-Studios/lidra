goal Wrong "Show what the checker refuses."

app Wrong for Wrong
  state title: Text = "Milk"

const loud = [Fill(Accent), Pad(Small), Fill(Alert)]

view Front(wrong: Wrong) { Words(wrong.title, look: loud) }

fn main(screen: Screen) { screen.run(Front) }
