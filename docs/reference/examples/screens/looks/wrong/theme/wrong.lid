app Wrong "Show what the checker refuses."
  state title: Text = "Milk"

const ours = standard_theme().copy(ink: Tint(light: 0x999999, dark: 0xFFFFFF))

view Front(wrong: Wrong) { Words(wrong.title) }
test ours.narrow == 600

fn main(screen: system.Screen) { screen.run(Front) }
