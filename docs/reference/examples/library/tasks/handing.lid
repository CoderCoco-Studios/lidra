goal Handing "Show a Queue and a Locked value shared by tasks."

module Handing for Handing

fn squares(numbers: List<Int>, into: Queue<Int>) {
  for number in numbers { into.put(number * number) }
  into.finish()
}

fn sum(of: Queue<Int>) -> Int {
  var total = 0
  for item in of { total += item }
  total
}

fn sum_of_squares(numbers: List<Int>) -> Int {
  const found: Queue<Int> = Queue(limit: 2)
  together {
    squares(numbers, into: found)
    const total = sum(of: found)
  }
  total
}
test sum_of_squares([1, 2, 3, 4]) == 30

fn counted(words: List<Text>) -> Int {
  const hits = Locked(start: 0, why: "Every task counts its own words here.")
  const done = words.map_together(fn(word) {
    hits.change(fn(count) { count + word.characters.count })
    word
  })
  hits.value + done.count - words.count
}
test counted(["tea", "milk", "rye"]) == 10

fn tally(votes: List<Text>) -> Map<Text, Int> {
  const all = Locked(
    start: ["tea": 0, "milk": 0],
    why: "Any task may count for any drink.",
  )
  const seen = votes.map_together(fn(vote) {
    all.change_at(
      place: vote,
      by: fn(count) { count + 1 },
    )
    vote
  })
  if seen.count == votes.count { all.value } else { [:] }
}
test tally(["tea", "milk", "tea"]) == ["tea": 2, "milk": 1]

fn marks(places: List<Int>) -> List<Int> {
  const cells = Locked(start: [0, 0, 0], why: "Any task may mark any cell.")
  const seen = places.map_together(fn(place) {
    cells.change_at(
      place,
      by: fn(count) { count + 1 },
    )
    place
  })
  if seen.count == places.count { cells.value } else { [] }
}
test marks([0, 2, 2, 1, 2]) == [1, 1, 3]

fn main(terminal: Terminal) {
  terminal.print("{sum_of_squares([1, 2, 3, 4])}")
  const letters = counted(["tea", "milk", "rye"])
  terminal.print("{letters}")
  const votes = tally(["tea", "milk", "tea"])
  const tea = votes["tea"] else 0
  terminal.print("{tea}")
  terminal.print(marks([0, 2, 2, 1, 2]).map(fn(n) { n.to_text() }).join(" "))
  const waiting: Queue<Text> = Queue(limit: 5)
  waiting.put("a")
  waiting.put("b")
  terminal.print("{waiting.waiting}")
}
