goal Part "Show a change to a part of a record that has rules."

module Part for Part

type Trip {
  from_day: Int
  to_day: Int
  rule in_order "A trip never ends before it starts." { from_day <= to_day }
}

fn later(trip: Trip) -> Trip {
  var moved = trip
  moved.to_day += 1
  moved
}
