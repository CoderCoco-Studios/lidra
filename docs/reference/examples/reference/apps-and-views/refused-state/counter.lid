app Counter "Count up."
  state count: Int = 0

action more() { count += 1 }

fn reset() { count = 0 }
