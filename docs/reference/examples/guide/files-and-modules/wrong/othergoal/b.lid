module B "B."
  rule two "Two."

export fn b() -> Int
  keeps two
{
  1
}
test two: b() == 1
