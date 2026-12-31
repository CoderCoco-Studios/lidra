goal Removed "Show a change to something that was removed from its pool."

module Removed for Removed

type Station {
  name: Text
}

fn main(terminal: Terminal) {
  var stations: Pool<Station> = Pool()
  const north = Pool.place(item: Station(name: "North"), into: shared stations)
  stations = stations.remove(north)
  stations[north] = Station(name: "Northgate")
  terminal.print("{stations.count}")
}
