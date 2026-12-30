goal Wrong "Show what the checker refuses."

app Wrong for Wrong
  state title: Text = "Milk"

error NoWords "Type something first."

action rename(words: Text) { title = words }

view Front(wrong: Wrong) { Edit(title: wrong.title) }

view Edit(title: Text) {
  state draft: Text = ""
  action typed(words: Text) fails NoWords {
    if words.is_empty() { fail NoWords }
    draft = words
  }
  Field(label: title, text: draft, change: Some(typed))
}

fn main(screen: Screen) { screen.run(Front) }
