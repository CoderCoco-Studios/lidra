module Trip "Describe a trip."

type Kind = Walk | Ride(wheels: Int)

type Seat: Int "A seat number."
  rule from_ten "Seats start at 10." { value >= 10 }

type Trip {
  name: Text
  far: Decimal
  kind: Kind
  stops: List<Text>
  notes: Map<Text, Int>
  seat: Seat
  back: Option<Text>
  fun: Bool
  day: Date
  long: Duration
}

fn main(terminal: system.Terminal) { terminal.print("trip") }
