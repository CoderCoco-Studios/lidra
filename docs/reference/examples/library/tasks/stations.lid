module Stations "Show a Pool of things that point at each other."

type Station {
  name: Text
  next: List<Ref<Station>>
}

fn line() -> Pool<Station> {
  var stations: Pool<Station> = Pool()
  const north = Pool.place(
    item: Station(name: "North", next: []),
    into: shared stations,
  )
  const south = Pool.place(
    item: Station(name: "South", next: [north]),
    into: shared stations,
  )
  stations[north] = Station(name: "North", next: [south])
  stations
}
test line().count == 2

fn names(stations: Pool<Station>) -> List<Text> {
  var all: List<Text> = []
  for _, station in stations { all = all.add(station.name) }
  all
}
test names(line()) == ["North", "South"]

fn after(stations: Pool<Station>, name: Text) -> List<Text> {
  var found: List<Text> = []
  for _, station in stations {
    if station.name != name { continue }
    for ref in station.next {
      if stations[ref] is Some(other) { found = found.add(other.name) }
    }
  }
  found
}
test after(stations: line(), name: "South") == ["North"]

fn run(terminal: system.Terminal) fails BadJson {
  var stations = line()
  terminal.print(names(stations).join(", "))
  terminal.print(after(stations, name: "North").join(", "))
  var first: List<Ref<Station>> = []
  for ref, _ in stations { first = first.add(ref) }
  const north = first[0] else bug "The line has two stations."
  const south = first[1] else bug "The line has two stations."
  if north != south { terminal.print("two different refs") }
  stations[north].name = "Northgate"
  terminal.print(names(stations).join(", "))
  const text = Json.write(stations)
  terminal.print(text)
  const back: Pool<Station> = try Json.read(text)
  if back[north] is Some(station) {
    terminal.print("read back: {station.name}")
  }
  stations = stations.remove(north)
  terminal.print("{stations.count}")
  if stations[north] is None { terminal.print("North is gone") }
  terminal.print(after(stations, name: "South").join(", "))
  const east = Pool.place(
    item: Station(name: "East", next: [south]),
    into: shared stations,
  )
  if east != north and stations[north] is None {
    terminal.print("the old ref still finds nothing")
  }
  terminal.print(names(stations).join(", "))
  stations = stations.remove(north)
  terminal.print("{stations.count}")
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    BadJson as problem => system.exit(1, saying: problem.message)
  }
}
