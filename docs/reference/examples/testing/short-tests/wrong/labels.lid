module Labels "Say how many items a list holds, in words a person would use."
  rule one_item "One item is called an item, not items."

fn label(count: Int) -> Text
  keeps one_item
{
  if count == 1 { "1 items" } else { "{count} items" }
}
test label(0) == "0 items"
test one_item: label(1) == "1 item"

fn main(terminal: system.Terminal) { terminal.print(label(3)) }
