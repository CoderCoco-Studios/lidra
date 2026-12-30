goal Wrong "Show what the checker refuses."

app Wrong for Wrong
  state title: Text = "Milk"

error NoWords "Type something first."

action rename(words: Text) { title = words }

view Front(wrong: Wrong) {
  Words(wrong.title)
  state open: Bool = false
  action show() { open = true }
  if open { Words("open") }
  Button(label: "Show", press: show())
}

fn main(screen: Screen) { screen.run(Front) }
