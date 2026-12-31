goal Shop "Take orders for tea."

module Shop for Shop

type Trip {
  from_day: Int
  to_day: Int
  rule in_order "A trip never ends before it starts." { from_day <= to_day }
}

fn longer(trip: Trip, days: Int) -> Trip fails Trip.in_order {
  try trip.copy(to_day: trip.to_day + days)
}

fn main(terminal: Terminal) {
  const trip = Trip(from_day: 1, to_day: 3)
  match longer(trip, days: 6) {
    changed => terminal.print("Ends on day {changed.to_day}")
    Trip.in_order as problem => terminal.print(problem.message)
  }
  match longer(trip, days: -20) {
    changed => terminal.print("Ends on day {changed.to_day}")
    Trip.in_order as problem => terminal.print(problem.message)
  }
}
