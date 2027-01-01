module Probe "Read a file."

export fn size(files: Files, name: Text) -> Int {
  with file = files.open(name) { file.size }
}
