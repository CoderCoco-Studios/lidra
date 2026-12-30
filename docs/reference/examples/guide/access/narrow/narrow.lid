goal Narrow "Show that a narrowed access can be narrowed again."

module Narrow for Narrow

fn read(files: Files, name: Text) -> Text {
  match files.read_text(name) {
    text => text
    NoSuchFile => "no such file"
    FileError(why) => why
  }
}

test {
  const files = Files.mock(["a/b/c.txt": "deep", "a/top.txt": "top"])
  read(files: files.inside("a").inside("b"), name: "c.txt") == "deep"
}
test {
  const files = Files.mock(["a/b/c.txt": "deep", "a/top.txt": "top"])
  read(
    files: files.inside("a").inside("b"),
    name: "../top.txt",
  ) == "it is outside the folder a/b"
}
