goal WordCount "Count how often each word is used in a text."

module WordCount for WordCount

fn counts(text: Text) -> Map<Text, Int> {
  var found: Map<Text, Int> = [:]
  for word in text.lowercase().words() {
    found[word] = (found[word] else 0) + 1
  }
  found
}
test counts("The cat. the dog") == ["the": 2, "cat": 1, "dog": 1]

fn main(terminal: Terminal) {
  const found = counts("the quick fox and the slow fox and the hen")
  const most = found.entries()
    .sorted_by(
      fn(entry) { entry.value },
      largest_first: true,
    )
    .take(3)
  for entry in most { terminal.print("{entry.value} {entry.key}") }
}
