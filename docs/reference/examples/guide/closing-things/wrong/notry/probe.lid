module Probe "Read a file."

export fn size(files: system.Files, name: Text) -> Int {
  with file = files.open(name) { file.size }
}
