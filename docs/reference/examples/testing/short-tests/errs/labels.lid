goal Labels "Say how many items a list holds."
  rule one_item "One item is called an item, not items."

module Labels for Labels

fn label(count: Int) -> Text
  keeps one_item
{
  if count == 1 { "1 item" } else { "{count} items" }
}
test one_item: label(1) == "1 item"
test label(2)
test plural: label(2) == "2 items"
test after [label(1)] count == 1
test typing ["1"] shows ["1 item"]
test { const two = label(2) }
test { label(2) }
