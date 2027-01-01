module Shop "Take orders for tea."

type Trip {
  from_day: Int
  to_day: Int
  rule in_order "A trip never ends before it starts." { from_day <= to_day }
}

fn main(terminal: system.Terminal) {
  var trip = Trip(from_day: 1, to_day: 3)
  trip.to_day = 0
  terminal.print("{trip.to_day}")
}
