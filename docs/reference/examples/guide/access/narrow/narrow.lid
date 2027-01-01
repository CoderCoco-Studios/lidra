module Narrow "Show that a narrowed access can be narrowed again."

fn read(files: system.Files, name: Text) -> Text {
  match files.read_text(name) {
    text => text
    NoSuchFile => "no such file"
    FileError(why) => why
  }
}

test {
  const files = system.Files.mock(["a/b/c.txt": "deep", "a/top.txt": "top"])
  read(files: files.inside("a").inside("b"), name: "c.txt") == "deep"
}
test {
  const files = system.Files.mock(["a/b/c.txt": "deep", "a/top.txt": "top"])
  read(
    files: files.inside("a").inside("b"),
    name: "../top.txt",
  ) == "it is outside the folder a/b"
}
