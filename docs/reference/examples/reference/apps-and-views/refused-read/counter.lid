app Counter "Count up."
  state count: Int = 0

action more() { count += 1 }

fn label() -> Text { "Count: {count}" }
