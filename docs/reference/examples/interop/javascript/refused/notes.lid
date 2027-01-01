module Notes "Show the note that is kept in a file."

import read_file_sync from js "node:fs"
  access everything "Its native part reads the disk."

fn main(terminal: system.Terminal) {
  match read_file_sync(path: "note.txt", encoding: "utf8") {
    JSError(said) => terminal.print(said)
    note => terminal.print(note.trimmed())
  }
}
