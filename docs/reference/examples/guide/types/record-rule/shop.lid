goal Shop "Take orders for tea."

module Shop for Shop

type Trip {
  from_day: Int
  to_day: Int
  rule in_order "A trip never ends before it starts." { from_day <= to_day }
  rule not_long "A trip lasts at most 30 days." { to_day - from_day <= 30 }
}

fn plan(from_day: Int, to_day: Int) -> Text {
  match Trip(from_day, to_day) {
    trip => "Away for {trip.to_day - trip.from_day} days"
    Trip.in_order as problem => problem.message
    Trip.not_long => "Too long"
  }
}

fn main(terminal: Terminal) {
  terminal.print(plan(from_day: 3, to_day: 9))
  terminal.print(plan(from_day: 9, to_day: 3))
  terminal.print(plan(from_day: 1, to_day: 90))
}
