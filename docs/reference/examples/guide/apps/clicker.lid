goal Clicker "Count presses of one button."

app Clicker for Clicker on terminal, page
  state count: Int = 0

action press() { count += 1 }

view Front(clicker: Clicker) {
  Column {
    Words("Pressed {clicker.count} times")
    Button(label: "Press", press: press())
  }
}

fn main(screen: Screen) { screen.run(Front) }

test doing [Press("Press"), Press("Press")] shows ["Pressed 2 times", "Press"]
