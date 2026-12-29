goal WordCount "Show which words a set of files uses most."
  rule any_case "Capital letters make no difference: The and the are one word."
  rule first_problem "When several files cannot be read, the first one named is reported."
  choice whole_files "Reads each file at once. Line by line lost: books fit in memory easily."

module WordCount for WordCount

const shown = 10

error NoFiles "Give the names of one or more files."

fn count(text: Text) -> Map<Text, Int>
  keeps any_case
{
  var counts: Map<Text, Int> = [:]
  for word in text.lowercase().words() {
    counts[word] = (counts[word] else 0) + 1
  }
  counts
}
test any_case: count("The cat. the dog")["the"] == Some(2)

fn merged(parts: List<Map<Text, Int>>) -> Map<Text, Int> {
  var sum: Map<Text, Int> = [:]
  for part in parts {
    for word, times in part { sum[word] = (sum[word] else 0) + times }
  }
  sum
}
test for any text: Text { merged([count(text), [:]]) == count(text) }

fn top(counts: Map<Text, Int>, most: Int) -> List<Text> {
  counts.entries()
    .sorted_by(
      fn(entry) { entry.value },
      largest_first: true,
    )
    .take(most)
    .map(fn(entry) { "{entry.value} {entry.key}" })
}
test top(counts: ["a": 1, "b": 3], most: 1) == ["3 b"]

fn report(files: Files, names: List<Text>) -> List<Text>
  fails NoFiles, NoSuchFile, FileError
  keeps first_problem, whole_files
{
  if names.is_empty() { fail NoFiles }
  const count_file = fn(name: Text) { count(try files.read_text(name)) }
  const parts = try names.map_together(count_file)
  top(counts: merged(parts), most: shown)
}
test first_problem: report(
  files: Files.mock(["b.txt": "x"]),
  names: ["a.txt", "b.txt", "c.txt"],
) fails NoSuchFile("a.txt")
test {
  const files = Files.mock(["a.txt": "the The", "b.txt": "the end"])
  report(files, names: ["a.txt", "b.txt"]) == ["3 the", "1 end"]
}

fn main(terminal: Terminal, settings: Settings, files: Files)
  fails NoFiles, NoSuchFile, FileError
{
  for line in try report(files, names: settings.words) { terminal.print(line) }
}
