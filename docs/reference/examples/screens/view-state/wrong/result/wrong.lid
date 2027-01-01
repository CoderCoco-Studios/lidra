app Wrong "Show what the checker refuses."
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

fn main(screen: system.Screen) { screen.run(Front) }
