goal Journal "Write down what happens, without leaving the terminal."
  rule no_blanks "A note without words is not kept."
  rule newest_last "Notes stay in the order they were written."
  choice clears "/clear is a word to type and not a button. A button lost: one wrong press would empty the journal."

app Journal for Journal on terminal, page
  state notes: List<Text> = []

error NoWords "Write something first."

action write(words: Text) fails NoWords
  keeps no_blanks, newest_last, clears
{
  if words.trimmed().is_empty() { fail NoWords }
  notes = if words == "/clear" { [] } else { notes.add(words) }
}

view Front(journal: Journal) {
  Page(title: "Journal") {
    Feed(label: "Notes", look: [Share(1)]) {
      for at, note in journal.notes keyed at { Words(note) }
      if journal.notes.is_empty() { Words("Nothing yet.", tone: Quiet) }
    }
    Writing(send: write)
  }
}

view Writing(send: fn(Text) -> Action) {
  state draft: Text = ""
  action typed(letters: Text) { draft = letters }
  action submit() -> Action {
    const sent = send(draft)
    draft = ""
    sent
  }
  Row(gap: Small, align: End) {
    Field(
      label: "Note",
      text: draft,
      change: Some(typed),
      enter: Some(submit()),
      lines: 4,
      offers: if draft.starts_with("/") { ["/clear"] } else { [] },
      look: [Share(1)],
    )
    Button(label: "Keep", press: submit(), look: [InTerminal([Hidden])])
  }
}

fn main(screen: Screen) { screen.run(Front) }

test no_blanks: doing [Enter("Note")] shows ["Write something first."]
test newest_last: doing [
  Type(into: "Note", text: "Rain"),
  Enter("Note"),
  Type(into: "Note", text: "Sun"),
  Enter("Note"),
] shows ["Rain", "Sun"]
test clears: doing [
  Type(into: "Note", text: "Rain"),
  Enter("Note"),
  Type(into: "Note", text: "/clear"),
  Enter("Note"),
] shows ["Nothing yet."]
