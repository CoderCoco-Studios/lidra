goal Probe "Use a Ref on the wrong pool."

module Probe for Probe

type Station {
  name: Text
}

type Train {
  name: Text
}

fn main(terminal: Terminal) {
  var stations: Pool<Station> = Pool()
  var trains: Pool<Train> = Pool()
  const north = Pool.place(item: Station("North"), into: shared stations)
  const express = Pool.place(item: Train("Express"), into: shared trains)
  const found = trains[north] else Train("None")
  terminal.print(
    "{found.name} {stations.count} {(trains[express] else found).name}",
  )
}
