goal Counter "Count the people who come through a door."

app Counter for Counter
  state count: Int = 0

action enter() { count += 1 }

action stamp(clock: Clock) { count += 1 }
