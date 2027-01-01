module NotAbove "Show keeps of a module that this one is not in."

import base from Shop

fn price() -> Decimal
  keeps Shop.fair
{
  base()
}
test price() == 2
