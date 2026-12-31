goal MadeRef "Show uses of Ref and Pool that the checker refuses."

module MadeRef for MadeRef

type Station {
  name: Text
}

type Train {
  number: Int
}

fn main(terminal: Terminal) {
  var stations: Pool<Station> = Pool()
  var trains: Pool<Train> = Pool()
  const north = Pool.place(item: Station(name: "North"), into: stations)
  const made: Ref<Station> = Ref(place: 0, turn: 1)
  const express = Pool.place(item: Train(number: 7), into: shared trains)
  if stations[express] is Some(station) { terminal.print(station.name) }
  terminal.print("{stations.count} {north == made}")
}
