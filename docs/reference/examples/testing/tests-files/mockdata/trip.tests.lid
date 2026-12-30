tests for Trip

test Trip.mock(seat: Seat(12)) == Trip(
  name: "text",
  far: 1,
  kind: Walk,
  stops: ["text"],
  notes: ["text": 1],
  seat: Seat(12),
  back: None,
  fun: false,
  day: Date(year: 2000, month: 1, day: 1),
  long: 1.seconds,
)
test Trip.mock().seat.value >= 10
