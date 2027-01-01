module Notes "List the notes that are still open."

import all from js "./store.js"

export type Note {
  title: Text
  done: Bool
}

fn open(notes: List<Note>) -> List<Text> {
  notes.filter(fn(note) { not note.done }).map(fn(note) { note.title })
}

fn run(terminal: system.Terminal) fails JSError {
  terminal.print(open(try all()).join(", "))
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    JSError as problem => system.exit(1, saying: problem.message)
  }
}

test open([
  Note(title: "a", done: true),
  Note(title: "b", done: false),
]) == ["b"]
