module Probe "Read a file."

export fn size(
  files: system.Files,
  name: Text,
) -> Int fails NoSuchFile, FileError {
  try with text = files.read_text(name) { text.characters.count }
}
