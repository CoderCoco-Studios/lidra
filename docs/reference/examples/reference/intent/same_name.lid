module SameName "Show two reasons with one name."
  rule capped "A fee has a top."

fn fee(days: Int) -> Int
  choice capped "Five is the top. Ten lost: readers stopped coming."
{
  if days > 5 { 5 } else { days }
}
test capped: fee(9) == 5
