goal Notes "List the notes that are still open."

module Notes for Notes

import all from js "./store.js" for Notes

export type Note {
  title: Text
  done: Bool
}

fn open(notes: List<Note>) -> List<Text> {
  notes.filter(fn(note) { not note.done }).map(fn(note) { note.title })
}

fn main(terminal: Terminal) fails JSError {
  terminal.print(open(try all()).join(", "))
}

test open([
  Note(title: "a", done: true),
  Note(title: "b", done: false),
]) == ["b"]
