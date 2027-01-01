goal Hotel "Tell the front desk who is in the house."
  rule no_guest_names "The name of a guest is never shown, only how many there are. Guests have been found by people they were hiding from."
  choice search_staff_only "A search looks only at staff, and a guest's name gives the same answer as a stranger's. Counting matching guests lost: it tells a searcher that the person is here."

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
  staff.map(staff_line).add("{guests} guests")
}
test no_guest_names: overview(people) == [
  "Ann Berg, room 1",
  "Di Holm, room 2",
  "2 guests",
]

fn search(everybody: List<Person>, word: Text) -> List<Text>
  keeps no_guest_names, search_staff_only
{
  const wanted = word.lowercase()
  const found = everybody.filter(fn(person) {
    person.role is Staff and person.name.lowercase().contains(wanted)
  })
  if found.is_empty() { return ["Nobody found."] }
  found.map(staff_line)
}
test search(everybody: people, word: "hOLm") == ["Di Holm, room 2"]
test search(everybody: people, word: "berg") == ["Ann Berg, room 1"]
test search(everybody: people, word: "zed") == ["Nobody found."]
test no_guest_names: search(
  everybody: people,
  word: "Bo Lind",
) == ["Nobody found."]
test search_staff_only: search(everybody: people, word: "lind") == search(
  everybody: people,
  word: "zed",
)

fn staff_line(person: Person) -> Text { "{person.name}, room {person.room}" }

fn main(terminal: system.Terminal, settings: system.Settings) {
  const word = settings.words.join(" ")
  const lines = if word.is_empty() {
    overview(people)
  } else {
    search(everybody: people, word)
  }
  for line in lines { terminal.print(line) }
}
