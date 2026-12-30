tests for Shop

import sample, Maker from tests Kettle

test {
  const maker = Maker()
  maker.orders == []
  label(sample()) == "1 x kettle (A-1)"
}
