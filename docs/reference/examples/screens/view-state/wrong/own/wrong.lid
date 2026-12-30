goal Wrong "Show what the checker refuses."

app Wrong for Wrong
  state title: Text = "Milk"

error NoWords "Type something first."

action rename(words: Text) { title = words }

view Front(wrong: Wrong) {
  state open: Bool = false
  state count: Int = 0
  action counted() { count += 1 }
  action show() -> Action {
    open = true
    counted()
  }
  if open { Words("{wrong.title} {count}") }
  Button(label: "Show", press: show())
}

fn main(screen: Screen) { screen.run(Front) }
