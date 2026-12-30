goal Clicker "Count presses on a screen."
  rule starts_empty "A fresh screen shows zero."

app Clicker for Clicker
  state count: Int = 0

action more() { count += 1 }

view Front(clicker: Clicker)
  keeps starts_empty
{
  Page(title: "Clicker") {
    Words("Count: {clicker.count}")
    Button(label: "More", press: more())
  }
}

fn main(screen: Screen) { screen.run(Front) }

test starts_empty: doing [] shows ["Count: 0"]
test doing [Press("More"), Press("More")] shows ["Count: 3"]
