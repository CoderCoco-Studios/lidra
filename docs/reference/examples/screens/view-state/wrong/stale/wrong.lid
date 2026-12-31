goal Wrong "Show what the checker refuses."

app Wrong for Wrong
  state title: Text = "Milk"

error NoWords "Type something first."

action rename(words: Text) { title = words }

view Front(wrong: Wrong) { Edit(title: wrong.title) }

view Edit(title: Text) {
  state draft: Text = title
  action typed(words: Text) { draft = words }
  Field(label: "Title", text: draft, change: Some(typed), done: Some(rename))
}

fn main(screen: Screen) { screen.run(Front) }
