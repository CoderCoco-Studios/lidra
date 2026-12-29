goal Hotel "Tell the front desk who is in the house."
  rule no_guest_names "The name of a guest is never shown, only how many there are. Guests have been found by people they were hiding from."

module Hotel for Hotel

type Person {
  name: Text
  room: Int
  role: Role
}

type Role = Staff | Guest

const people = [
  Person(name: "Ann Berg", room: 1, role: Staff),
  Person(name: "Bo Lind", room: 12, role: Guest),
  Person(name: "Cy Berg", room: 14, role: Guest),
  Person(name: "Di Holm", room: 2, role: Staff),
]

fn overview(everybody: List<Person>) -> List<Text>
  keeps no_guest_names
{
  const staff = everybody.filter(fn(person) { person.role is Staff })
  const guests = everybody.count - staff.count
  staff.map(fn(person) { "{person.name}, room {person.room}" })
    .add("{guests} guests")
}
test no_guest_names: overview(people) == [
  "Ann Berg, room 1",
  "Di Holm, room 2",
  "2 guests",
]

fn main(terminal: Terminal) {
  for line in overview(people) { terminal.print(line) }
}
