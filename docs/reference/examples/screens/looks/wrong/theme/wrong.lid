goal Wrong "Show what the checker refuses."

app Wrong for Wrong
  state title: Text = "Milk"

const ours = standard_theme().copy(ink: Tint(light: 0x999999, dark: 0xFFFFFF))

view Front(wrong: Wrong) { Words(wrong.title) }
test ours.narrow == 600

fn main(screen: Screen) { screen.run(Front) }
