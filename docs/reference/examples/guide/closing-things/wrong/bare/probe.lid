goal Probe "Read the size of a file."

module Probe for Probe

export fn size(files: Files, name: Text) -> Int fails NoSuchFile, FileError {
  try files.open(name).size
}
