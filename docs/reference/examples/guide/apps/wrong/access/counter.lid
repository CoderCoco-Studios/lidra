app Counter "Count the people who come through a door."
  state count: Int = 0

action enter() { count += 1 }

action stamp(clock: system.Clock) { count += 1 }
