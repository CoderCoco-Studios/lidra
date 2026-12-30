goal Trips "Plan trips that make sense."
  choice whole_days "Days are whole numbers. Hours lost: tickets carry only dates."

module Trips for Trips

type Trip keeps whole_days {
  from_day: Int
  to_day: Int
  note: Option<Text>
  rule in_order "A trip never ends before it starts." { from_day <= to_day }
  rule short "A trip is at most 30 days." { to_day - from_day <= 30 }
}

type Percent: Int "A share of 100."
  rule in_range "From 0 to 100." { value >= 0 and value <= 100 }

type Payment = Cash | Card(last4: Text) | Transfer(bank: Text, reference: Text)

const weekend = Trip(from_day: 6, to_day: 7, note: None)

const half = Percent(50)

fn planned(from_day: Int, to_day: Int) -> Text {
  match Trip(from_day, to_day, note: Some("planned")) {
    trip => "{trip.to_day - trip.from_day} days"
    Trip.in_order as problem => problem.message
    Trip.short as problem => problem.message
  }
}

fn longer(trip: Trip, by: Int) -> Trip fails Trip.in_order, Trip.short {
  try trip.copy(to_day: trip.to_day + by)
}

fn paid(payment: Payment) -> Text {
  match payment {
    Cash => "cash"
    Card(last4) => "card ending {last4}"
    Transfer(bank, reference) => "{bank}, {reference}"
  }
}

fn main(terminal: Terminal) {
  terminal.print(planned(from_day: 9, to_day: 2))
  terminal.print(planned(from_day: 1, to_day: 90))
  terminal.print(planned(from_day: 1, to_day: 5))
  match longer(trip: weekend, by: 40) {
    trip => terminal.print("{trip.to_day}")
    Trip.in_order as problem => terminal.print(problem.message)
    Trip.short as problem => terminal.print(problem.message)
  }
  terminal.print("{half.value}")
  terminal.print(paid(Card("4242")))
  terminal.print(paid(Transfer(bank: "North", reference: "A1")))
}
