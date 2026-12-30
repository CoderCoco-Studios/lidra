goal Pipeline "Count the words of many lines while they are still being read."
  rule all_counted "Every line that is read is counted exactly once."
  choice one_reader "One task reads and one counts, joined by a queue. A list of all lines lost: it would hold the whole input in memory."

module Pipeline for Pipeline

fn feed(lines: List<Text>, into: Queue<Text>) {
  for line in lines { into.put(line) }
  into.finish()
}

fn count_words(from: Queue<Text>) -> Int
  keeps all_counted
{
  var words = 0
  for line in from { words += line.words().count }
  words
}

fn counted(lines: List<Text>) -> Int
  keeps one_reader
{
  const waiting: Queue<Text> = Queue(limit: 2)
  together {
    feed(lines, into: waiting)
    const words = count_words(waiting)
  }
  words
}
test all_counted: counted(["one two", "three", "four five six"]) == 6
test one_reader: counted([]) == 0

fn main(terminal: Terminal) {
  const typed = terminal.lines()
  var lines: List<Text> = []
  for line in typed { lines = lines.add(line) }
  terminal.print("{counted(lines)} words")
}
