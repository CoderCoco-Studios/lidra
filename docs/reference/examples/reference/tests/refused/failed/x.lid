module X "Try things."

fn label(count: Int) -> Text {
  if count == 1 { "item" } else { "items" }
}

test label(1) == "items"
