goal Tally "Count how often each word appears, with several tasks counting."
  rule nothing_missed "Every word is counted exactly once."

module Tally for Tally

fn tally(lines: List<Text>) -> Map<Text, Int>
  keeps nothing_missed
{
  const seen: Locked<Map<Text, Int>> = Locked(
    start: [:],
    why: "Any task may meet any word, so the tasks cannot each take a part.",
  )
  lines.each_together(fn(line) {
    for word in line.words() {
      seen.change(fn(counts) { one_more(counts, word) })
    }
  })
  seen.value
}
test nothing_missed: tally(["tea and cake", "tea and tea"]) == [
  "tea": 3,
  "and": 2,
  "cake": 1,
]

fn one_more(counts: Map<Text, Int>, word: Text) -> Map<Text, Int> {
  counts.joined([word: (counts[word] else 0) + 1])
}

fn main(terminal: Terminal) {
  const counts = tally(["tea and cake", "tea and tea"])
  for word, count in counts { terminal.print("{word}: {count}") }
}
