goal Probe "Change a station that was removed."

module Probe for Probe

type Station {
  name: Text
}

fn main(terminal: Terminal) {
  var stations: Pool<Station> = Pool()
  const north = Pool.place(item: Station("North"), into: shared stations)
  stations = stations.remove(north)
  stations[north] = Station("Far North")
  terminal.print("{stations.count}")
}
