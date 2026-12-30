goal NotAbove "Show keeps of a goal that is not above this one."

module NotAbove for NotAbove

import base from Shop

fn price() -> Decimal
  keeps Shop.fair
{
  base()
}
test price() == 2
