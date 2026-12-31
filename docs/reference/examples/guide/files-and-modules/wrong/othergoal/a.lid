goal A "A."
  rule one "One."

module A for A

import b from B

export fn a() -> Int
  keeps B.two
{
  b()
}
test one: a() == 1
