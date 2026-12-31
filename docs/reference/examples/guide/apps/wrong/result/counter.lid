goal Counter "Count the people who come through a door."

app Counter for Counter
  state count: Int = 0

action enter() { count += 1 }

action more() -> Int {
  count += 1
  count
}
