goal B "B."
  rule two "Two."

module B for B

export fn b() -> Int
  keeps two
{
  1
}
test two: b() == 1
