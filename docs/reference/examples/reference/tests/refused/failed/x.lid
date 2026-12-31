goal X "Try things."

module X for X

fn label(count: Int) -> Text {
  if count == 1 { "item" } else { "items" }
}

test label(1) == "items"
