goal Hotel "Tell the front desk who is in the house."
  choice guests_by_name "A search names guests too. Only counting them, as the overview does, lost: the desk must be able to find anybody."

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

fn shown(person: Person) -> Text { "{person.name}, room {person.room}" }

fn overview(everybody: List<Person>) -> List<Text> {
  const staff = everybody.filter(fn(person) { person.role is Staff })
  const guests = everybody.count - staff.count
  staff.map(shown).add("{guests} guests")
}
test overview(people) == ["Ann Berg, room 1", "Di Holm, room 2", "2 guests"]

fn search(everybody: List<Person>, word: Text) -> List<Text>
  keeps guests_by_name
{
  const wanted = word.lowercase()
  const found = everybody.filter(fn(person) {
    person.name.lowercase().contains(wanted)
  })
  if found.is_empty() { return ["Nobody found."] }
  found.map(shown)
}
test guests_by_name: search(
  everybody: people,
  word: "lind",
) == ["Bo Lind, room 12"]
test search(everybody: people, word: "BERG") == [
  "Ann Berg, room 1",
  "Cy Berg, room 14",
]
test search(everybody: people, word: "holm") == ["Di Holm, room 2"]
test search(everybody: people, word: "zed") == ["Nobody found."]

fn answer(everybody: List<Person>, words: List<Text>) -> List<Text> {
  const word = words.join(between: " ").trimmed()
  if word.is_empty() { overview(everybody) } else { search(everybody, word) }
}
test answer(everybody: people, words: []) == overview(people)
test answer(everybody: people, words: ["holm"]) == ["Di Holm, room 2"]
test answer(everybody: people, words: ["ann", "berg"]) == ["Ann Berg, room 1"]

fn main(terminal: system.Terminal, settings: system.Settings) {
  for line in answer(everybody: people, words: settings.words) {
    terminal.print(line)
  }
}
