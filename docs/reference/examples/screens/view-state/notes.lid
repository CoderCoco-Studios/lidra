goal Notes "Keep short notes that can be reworded."

app Notes for Notes
  state notes: List<Note> = [Note(id: 1, words: "Water the plants")]

type Note {
  id: Int
  words: Text
}

action reword(id: Int, words: Text) {
  for at, note in notes {
    if note.id == id { notes[at] = note.copy(words) }
  }
}

view Front(all: Notes) {
  Page(title: "Notes") {
    Column(gap: Small) {
      for note in all.notes keyed note.id { NoteRow(note) }
    }
  }
}

view NoteRow(note: Note) {
  state edited: Option<Text> = None
  state open: Bool = false
  action show() { open = true }
  action typed(words: Text) { edited = Some(words) }
  action finish() -> Option<Action> {
    const words = edited
    edited = None
    open = false
    match words {
      Some(new) => Some(reword(id: note.id, words: new))
      None => None
    }
  }
  if open {
    Row(gap: Small) {
      Field(
        label: "Note {note.id}",
        text: edited else note.words,
        change: Some(typed),
      )
      Button(label: "Done", press: finish())
    }
  } else {
    Row(gap: Small) {
      Words(note.words)
      Button(label: "Reword", press: show())
    }
  }
}

fn main(screen: Screen) { screen.run(Front) }

test doing [
  Press("Reword"),
  Type(into: "Note 1", text: "Water the ferns"),
  Press("Done"),
] shows ["Water the ferns", "Reword"]
test doing [Press("Reword"), Press("Done")] shows ["Water the plants"]
