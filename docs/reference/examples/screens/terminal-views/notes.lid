goal Notes "Write down what happens, without leaving the terminal."
  rule no_blanks "A note without words is not kept."
  rule newest_last "Notes stay in the order they were written."

app Notes for Notes on terminal, page
  state notes: List<Text> = []
  state loud: Bool = false

error NoWords "Write something first."

action write(words: Text) fails NoWords
  keeps no_blanks, newest_last
{
  if words.trimmed().is_empty() { fail NoWords }
  notes = if words == "/clear" { [] } else { notes.add(words) }
}

action shout() { loud = not loud }

view Front(journal: Notes) {
  Page(title: "Notes") {
    Feed(label: "Notes", look: [Share(1)]) {
      for at, note in journal.notes keyed at {
        Words(if journal.loud { note.uppercase() } else { note })
      }
      if journal.notes.is_empty() { Words("Nothing yet.", tone: Quiet) }
    }
    Progress(label: "Page filled", part: Some(journal.notes.count / 10))
    Toggle(label: "Loud", on: journal.loud, press: shout())
    Writing(send: write)
    Shortcut(label: "Loud", keys: [ControlKey, Character("l")], press: shout())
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
    Hint(words: "Enter keeps the note. /clear empties the list.") {
      Field(
        label: "Note",
        text: draft,
        change: Some(typed),
        enter: Some(submit()),
        lines: 4,
        offers: if draft.starts_with("/") { ["/clear"] } else { [] },
        look: [Share(1)],
      )
    }
    Button(
      label: "Keep",
      press: submit(),
      tone: Strong,
      look: [InTerminal([Hidden])],
    )
  }
}

fn main(screen: Screen) { screen.run(Front) }

test no_blanks: doing [Enter("Note")] shows ["Write something first."]
test newest_last: doing [
  Type(into: "Note", text: "Rain"),
  Enter("Note"),
  Type(into: "Note", text: "Sun"),
  Enter("Note"),
] shows ["Rain", "Sun", "Page filled: 20%"]
