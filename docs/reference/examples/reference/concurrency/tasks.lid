goal Tasks "Show tasks, queues and locked values."
  rule in_order "Results stand in the order of the list, whichever task ends first."
  rule every_count "No count is lost when many tasks count at once."

module Tasks for Tasks

error TooLong(word: Text) "\"{word}\" is too long."

fn length(word: Text) -> Int fails TooLong {
  const size = word.characters.count
  if size > 5 { fail TooLong(word) }
  size
}

fn lengths(words: List<Text>) -> List<Int> fails TooLong
  keeps in_order
{
  try words.map_together(length, limit: 2)
}

fn both(left: Text, right: Text) -> Int fails TooLong {
  together {
    const first = try length(left)
    const second = try length(right)
  }
  first + second
}

fn counted(words: List<Text>) -> Int
  keeps every_count
{
  const seen = Locked(start: 0, why: "Every task adds the words it saw.")
  words.each_together(fn(word) {
    seen.change(fn(count) { count + word.characters.count })
  })
  seen.value
}

fn relayed(words: List<Text>) -> List<Text> {
  const line: Queue<Text> = Queue(limit: 2)
  const send = fn() {
    for word in words { line.put(word.uppercase()) }
    line.finish()
  }
  together {
    send()
    const heard = taken(line)
  }
  heard
}

fn taken(line: Queue<Text>) -> List<Text> {
  var all: List<Text> = []
  for word in line { all = all.add(word) }
  all
}

test in_order: lengths(["tea", "milk", "a"]) == [3, 4, 1]
test lengths(["tea", "marmalade", "porridge"]) fails TooLong("marmalade")
test both(left: "tea", right: "milk") == 7
test both(left: "marmalade", right: "porridge") fails TooLong("marmalade")
test every_count: counted(["tea", "milk", "cake", "jam"]) == 14
test relayed(["tea", "milk", "jam"]) == ["TEA", "MILK", "JAM"]
