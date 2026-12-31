goal Wrong "Show what the checker refuses."

app Wrong for Wrong
  state title: Text = "Milk"

error NoWords "Type something first."

action rename(words: Text) { title = words }

view Front(wrong: Wrong) {
  state open: Bool = false
  action show() -> Bool {
    open = true
    open
  }
  if open { Words(wrong.title) }
  Button(label: "Show", press: rename("x"))
}

fn main(screen: Screen) { screen.run(Front) }
