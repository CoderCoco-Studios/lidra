goal Counter "Count up."

app Counter for Counter
  state count: Int = 0

action more() { count += 1 }

fn label() -> Text { "Count: {count}" }
