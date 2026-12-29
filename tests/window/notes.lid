goal Try "Keep short notes."

app Try for Try on window
  state notes: List<Text> = []

action add(words: Text) { notes = notes.add(words) }
action undo() { notes = [] }

view Front(app_now: Try) {
  Page(title: if app_now.notes.is_empty() { "Empty" } else { "Kept {app_now.notes.count}" }, back: Some(undo())) {
    Adder()
    for at, words in app_now.notes keyed at { Words(words) }
  }
}

view Adder() {
  state draft: Text = ""
  action typed(letters: Text) { draft = letters }
  action submit() -> Action {
    const sent = add(draft)
    draft = ""
    sent
  }
  Field(label: "Note", text: draft, change: Some(typed), enter: Some(submit()))
}

fn main(screen: Screen, terminal: Terminal) {
  screen.run(
    Front,
    save: fn(app_now) { terminal.print("saved {app_now.notes.count}") },
  )
  terminal.print("over")
}
