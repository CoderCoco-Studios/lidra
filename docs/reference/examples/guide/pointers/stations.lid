goal Stations "Find the way between two stations of a railway."
  rule both_ways "A track can be used in both directions."
  choice pool "Stations point at each other in a pool. Names in every station lost: each step would be a search."

module Stations for Stations

type Station {
  name: Text
  next: List<Ref<Station>>
}

fn join(shared line: Pool<Station>, one: Ref<Station>, two: Ref<Station>)
  keeps both_ways
{
  add(shared line, from: one, next: two)
  add(shared line, from: two, next: one)
}

fn add(shared line: Pool<Station>, from: Ref<Station>, next: Ref<Station>) {
  const known = line[from] else bug "Both stations were just placed."
  line[from].next = known.next.add(next)
}

fn railway(names: List<Text>) -> Pool<Station>
  keeps pool
{
  var line: Pool<Station> = Pool()
  var last: Option<Ref<Station>> = None
  for name in names {
    const here = Pool.place(item: Station(name, next: []), into: shared line)
    if last is Some(before) { join(shared line, one: before, two: here) }
    last = Some(here)
  }
  line
}

fn neighbors(line: Pool<Station>, name: Text) -> List<Text> {
  var found: List<Text> = []
  for _, station in line {
    if station.name == name {
      for ref in station.next {
        if line[ref] is Some(other) { found = found.add(other.name) }
      }
    }
  }
  found
}
test pool: neighbors(line: railway(["A", "B", "A"]), name: "B") == ["A", "A"]
test both_ways: neighbors(line: railway(["A", "B", "C"]), name: "B") == [
  "A",
  "C",
]

fn main(terminal: Terminal) {
  const line = railway(["North", "Middle", "South"])
  const near = neighbors(line, name: "Middle").join(" and ")
  terminal.print("From Middle you can go to {near}.")
}
