module Probe "Change a station that was removed."

type Station {
  name: Text
}

fn main(terminal: system.Terminal) {
  var stations: Pool<Station> = Pool()
  const north = Pool.place(item: Station("North"), into: shared stations)
  stations = stations.remove(north)
  stations[north] = Station("Far North")
  terminal.print("{stations.count}")
}
