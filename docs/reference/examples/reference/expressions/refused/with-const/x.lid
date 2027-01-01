module X "Try things."

fn size(files: system.Files) -> Int fails NoSuchFile, FileError {
  const file = try files.open("a.txt")
  file.size
}
