module Probe "Read the first line of a file."

export fn first(
  files: system.Files,
  name: Text,
) -> Text fails NoSuchFile, FileError {
  const file = try files.open(name)
  var found = ""
  for line in try file.lines() {
    found = line
    break
  }
  found
}
