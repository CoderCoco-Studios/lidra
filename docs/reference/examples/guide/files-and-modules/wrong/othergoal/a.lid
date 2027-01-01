module A "A."
  rule one "One."

import b from B

export fn a() -> Int
  keeps B.two
{
  b()
}
test one: a() == 1
