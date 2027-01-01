module Opening "Show with and together."

fn longest(files: system.Files, name: Text) -> Int fails NoSuchFile, FileError {
  try with file = files.open(name) {
    var longest_yet = 0
    for line in try file.lines() { longest_yet = most(a: longest_yet, b: line.characters.count) }
    longest_yet
  }
}

fn copy(files: system.Files, from_name: Text, to_name: Text) fails NoSuchFile, FileError {
  try with source = files.open(from_name), target = files.create(to_name) {
    for line in try source.lines() { try target.write_line(line) }
  }
}

fn sizes(files: system.Files) -> Int fails NoSuchFile, FileError {
  together {
    const first = try longest(files, name: "a.txt")
    const second = try longest(files, name: "b.txt")
  }
  first + second
}

test {
  const files = system.Files.mock(["a.txt": "one\nthree", "b.txt": "two"])
  try copy(files, from_name: "a.txt", to_name: "c.txt")
  sizes(files) == 8 and files.read_text("c.txt") == "one\nthree\n"
}
