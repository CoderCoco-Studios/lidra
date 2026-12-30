goal Probe "Read a file."

module Probe for Probe

export fn size(files: Files, name: Text) -> Int {
  with file = files.open(name) { file.size }
}
