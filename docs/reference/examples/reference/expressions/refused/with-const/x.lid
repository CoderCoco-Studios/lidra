goal X "Try things."

module X for X

fn size(files: Files) -> Int fails NoSuchFile, FileError {
  const file = try files.open("a.txt")
  file.size
}
